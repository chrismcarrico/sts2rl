"""Questions across a batch's runs, as SQL over the tables of `facts.py`.

Every view works on a selection of (run, seat) pairs: the players whose runs match the filters.
Rates are per player-run. Win rates of runs that had a card or relic are correlations: a card
seen in more final decks of long runs looks better partly because long runs have more cards.
Each row carries its sample size, and `baseline` gives the selection's overall numbers to
compare against.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import duckdb

# Decisions that offer cards as a reward (pick one or skip).
CARD_REWARDS = ("CardReward", "ChooseACard", "SimpleGridForRewards")


@dataclass
class Selection:
    character: str | None = None
    policy: str | None = None
    ascension: int | None = None
    players: int | None = None

    def cte(self) -> tuple[str, list[Any]]:
        where, args = [], []
        if self.character:
            where.append("s.character = ?")
            args.append(self.character)
        if self.policy:
            where.append("r.policy = ?")
            args.append(self.policy)
        if self.ascension is not None:
            where.append("r.ascension = ?")
            args.append(self.ascension)
        if self.players is not None:
            where.append("r.players = ?")
            args.append(self.players)
        cond = f"WHERE {' AND '.join(where)}" if where else ""
        sql = (
            "sel AS (SELECT s.run_id, s.seat, s.character, r.victory, r.floor, r.act, r.tanky, r.policy "
            f"FROM seats s JOIN runs r USING (run_id) {cond})"
        )
        return sql, args


def _rows(con: duckdb.DuckDBPyConnection, sql: str, args: list[Any]) -> list[dict[str, Any]]:
    cur = con.execute(sql, args)
    names = [d[0] for d in cur.description]
    return [dict(zip(names, r)) for r in cur.fetchall()]


def baseline(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    return _rows(
        con,
        f"WITH {cte} SELECT count(*) AS n, avg(victory::INTEGER) AS win_rate, avg(floor) AS avg_floor, "
        "count(*) FILTER (WHERE tanky) AS tanky FROM sel",
        args,
    )[0]


def overview(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    group = lambda col: _rows(  # noqa: E731
        con,
        f"WITH {cte} SELECT {col} AS key, count(*) AS n, count(*) FILTER (WHERE victory) AS wins, "
        f"avg(victory::INTEGER) AS win_rate, avg(floor) AS avg_floor FROM sel GROUP BY 1 ORDER BY n DESC, key",
        args,
    )
    floors = _rows(
        con,
        f"WITH {cte} SELECT floor, count(*) FILTER (WHERE NOT victory) AS ended, count(*) FILTER (WHERE victory) AS won "
        "FROM sel GROUP BY floor ORDER BY floor",
        args,
    )
    killers = _rows(
        con,
        f"WITH {cte} SELECT f.encounter, any_value(n.name) AS name, any_value(f.room) AS room, min(f.act) AS act, count(*) AS deaths "
        "FROM fights f JOIN sel USING (run_id, seat) LEFT JOIN name n ON n.kind = 'encounter' AND n.id = f.encounter "
        "WHERE f.result = 'loss' GROUP BY 1 ORDER BY deaths DESC LIMIT 12",
        args,
    )
    return {"baseline": baseline(con, sel), "by_character": group("character"), "by_policy": group("policy"), "floors": floors, "killers": killers}


def cards(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    rewards = ", ".join(f"'{d}'" for d in CARD_REWARDS)
    sql = f"""
    WITH {cte},
    rew AS (SELECT o.option_id AS id, count(*) AS offered, count(*) FILTER (WHERE o.picked) AS picked
            FROM offers o JOIN sel USING (run_id, seat)
            WHERE o.option_kind = 'card' AND o.decision IN ({rewards}) GROUP BY 1),
    shop AS (SELECT o.option_id AS id, count(*) AS shop_offered, count(*) FILTER (WHERE o.picked) AS bought
             FROM offers o JOIN sel USING (run_id, seat) WHERE o.option_kind = 'shop_card' GROUP BY 1),
    edits AS (SELECT o.option_id AS id,
                     count(*) FILTER (WHERE o.picked AND o.decision = 'DeckForRemoval') AS removed,
                     count(*) FILTER (WHERE o.picked AND o.decision = 'DeckForUpgrade') AS upgraded,
                     count(*) FILTER (WHERE o.picked AND o.decision = 'DeckForTransformation') AS transformed
              FROM offers o JOIN sel USING (run_id, seat) WHERE o.option_kind = 'card' GROUP BY 1),
    fin AS (SELECT d.id, count(*) AS runs_with, avg(sel.victory::INTEGER) AS win_with, avg(sel.floor) AS floor_with
            FROM (SELECT DISTINCT run_id, seat, id FROM items WHERE what = 'card') d JOIN sel USING (run_id, seat) GROUP BY 1),
    src AS (SELECT s.id, count(*) AS runs_played, sum(s.triggers) AS plays, sum(s.damage) AS damage, sum(s.block) AS block
            FROM sources s JOIN sel USING (run_id, seat) WHERE s.kind = 'card' GROUP BY 1),
    ids AS (SELECT id FROM rew UNION SELECT id FROM shop UNION SELECT id FROM fin UNION SELECT id FROM src)
    SELECT ids.id, n.name, n.rarity, n.card_type, n.text,
           coalesce(rew.offered, 0) AS offered, coalesce(rew.picked, 0) AS picked, rew.picked / nullif(rew.offered, 0) AS pick_rate,
           coalesce(shop.shop_offered, 0) AS shop_offered, coalesce(shop.bought, 0) AS bought,
           coalesce(edits.removed, 0) AS removed, coalesce(edits.upgraded, 0) AS upgraded, coalesce(edits.transformed, 0) AS transformed,
           coalesce(fin.runs_with, 0) AS runs_with, fin.win_with, fin.floor_with,
           coalesce(src.runs_played, 0) AS runs_played, coalesce(src.plays, 0) AS plays,
           src.damage / nullif(src.plays, 0) AS damage_per_play, src.block / nullif(src.plays, 0) AS block_per_play,
           src.damage / nullif(src.runs_played, 0) AS damage_per_run
    FROM ids LEFT JOIN rew USING (id) LEFT JOIN shop USING (id) LEFT JOIN edits USING (id) LEFT JOIN fin USING (id)
         LEFT JOIN src USING (id) LEFT JOIN name n ON n.kind = 'card' AND n.id = ids.id
    ORDER BY offered DESC, runs_with DESC
    """
    return {"baseline": baseline(con, sel), "rows": _rows(con, sql, args)}


def relics(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    sql = f"""
    WITH {cte},
    off AS (SELECT o.option_id AS id, count(*) AS offered, count(*) FILTER (WHERE o.picked) AS picked,
                   count(*) FILTER (WHERE o.option_kind = 'shop_relic') AS shop_offered,
                   count(*) FILTER (WHERE o.option_kind = 'shop_relic' AND o.picked) AS bought
            FROM offers o JOIN sel USING (run_id, seat)
            WHERE o.option_kind IN ('relic', 'shop_relic', 'event_relic') GROUP BY 1),
    fin AS (SELECT d.id, count(*) AS runs_with, avg(sel.victory::INTEGER) AS win_with, avg(sel.floor) AS floor_with
            FROM (SELECT DISTINCT run_id, seat, id FROM items WHERE what = 'relic') d JOIN sel USING (run_id, seat) GROUP BY 1),
    src AS (SELECT s.id, count(*) AS runs_active, sum(s.triggers) AS triggers, sum(s.damage) AS damage, sum(s.block) AS block,
                   sum(s.heal) AS heal, sum(s.modified) AS modified
            FROM sources s JOIN sel USING (run_id, seat) WHERE s.kind = 'relic' GROUP BY 1),
    ids AS (SELECT id FROM off UNION SELECT id FROM fin UNION SELECT id FROM src)
    SELECT ids.id, n.name, n.rarity, n.text,
           coalesce(off.offered, 0) AS offered, coalesce(off.picked, 0) AS picked, off.picked / nullif(off.offered, 0) AS pick_rate,
           coalesce(off.shop_offered, 0) AS shop_offered, coalesce(off.bought, 0) AS bought,
           coalesce(fin.runs_with, 0) AS runs_with, fin.win_with, fin.floor_with,
           coalesce(src.runs_active, 0) AS runs_active,
           src.triggers / nullif(fin.runs_with, 0) AS triggers_per_run, src.damage / nullif(fin.runs_with, 0) AS damage_per_run,
           src.block / nullif(fin.runs_with, 0) AS block_per_run, src.heal / nullif(fin.runs_with, 0) AS heal_per_run,
           src.modified / nullif(fin.runs_with, 0) AS modified_per_run
    FROM ids LEFT JOIN off USING (id) LEFT JOIN fin USING (id) LEFT JOIN src USING (id)
         LEFT JOIN name n ON n.kind = 'relic' AND n.id = ids.id
    ORDER BY runs_with DESC, offered DESC
    """
    return {"baseline": baseline(con, sel), "rows": _rows(con, sql, args)}


def fights(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    sql = f"""
    WITH {cte}
    SELECT f.encounter AS id, n.name, any_value(f.room) AS room, min(f.act) AS act, count(*) AS fights,
           count(*) FILTER (WHERE f.result = 'loss') AS losses, avg((f.result = 'loss')::INTEGER) AS loss_rate,
           avg(f.rounds) AS rounds,
           avg(f.hp_start - f.hp_end) FILTER (WHERE NOT sel.tanky) AS hp_lost,
           avg((f.hp_start - f.hp_end) / nullif(f.max_hp, 0)) FILTER (WHERE NOT sel.tanky) AS hp_lost_pct,
           count(*) FILTER (WHERE NOT sel.tanky) AS hp_n,
           avg(f.damage_dealt) AS damage_dealt
    FROM fights f JOIN sel USING (run_id, seat) LEFT JOIN name n ON n.kind = 'encounter' AND n.id = f.encounter
    GROUP BY f.encounter, n.name
    ORDER BY losses DESC, fights DESC
    """
    return {"baseline": baseline(con, sel), "rows": _rows(con, sql, args)}


def choices(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    path = _rows(
        con,
        f"""WITH {cte}
        SELECT o.option_id AS id, count(*) AS offered, count(*) FILTER (WHERE o.picked) AS picked,
               avg(o.picked::INTEGER) AS pick_rate,
               avg(o.picked::INTEGER) FILTER (WHERE NOT sel.tanky AND o.hp < 0.5 * o.max_hp) AS pick_rate_low_hp
        FROM offers o JOIN sel USING (run_id, seat) WHERE o.decision = 'Map' GROUP BY 1 ORDER BY offered DESC""",
        args,
    )
    # Rest-site picks by HP when deciding (tanky runs have no meaningful HP).
    rest = _rows(
        con,
        f"""WITH {cte}
        SELECT least(3, floor(4.0 * o.hp / nullif(o.max_hp, 0)))::INTEGER AS bucket, o.option_id AS id, count(*) AS picked
        FROM offers o JOIN sel USING (run_id, seat)
        WHERE o.decision = 'RestSite' AND o.picked AND NOT sel.tanky GROUP BY 1, 2 ORDER BY 1, 3 DESC""",
        args,
    )
    rest_offered = _rows(
        con,
        f"""WITH {cte}
        SELECT o.option_id AS id, count(*) AS offered, count(*) FILTER (WHERE o.picked) AS picked
        FROM offers o JOIN sel USING (run_id, seat) WHERE o.decision = 'RestSite' GROUP BY 1 ORDER BY picked DESC""",
        args,
    )
    skips = _rows(
        con,
        f"""WITH {cte}
        SELECT count(DISTINCT (o.run_id, o.d)) FILTER (WHERE o.skipped OR (o.picked AND o.option_kind = 'skip')) AS skipped,
               count(DISTINCT (o.run_id, o.d)) AS rewards
        FROM offers o JOIN sel USING (run_id, seat) WHERE o.decision = 'CardReward'""",
        args,
    )[0]
    return {"baseline": baseline(con, sel), "path": path, "rest": rest, "rest_offered": rest_offered, "card_skips": skips}


VIEWS = {"overview": overview, "cards": cards, "relics": relics, "fights": fights, "choices": choices}


def facets(con) -> dict[str, list[Any]]:
    one = lambda sql: [r[0] for r in con.execute(sql).fetchall() if r[0] is not None]  # noqa: E731
    return {
        "character": one("SELECT DISTINCT character FROM seats ORDER BY 1"),
        "policy": one("SELECT DISTINCT policy FROM runs ORDER BY 1"),
        "ascension": one("SELECT DISTINCT ascension FROM runs ORDER BY 1"),
        "players": one("SELECT DISTINCT players FROM runs ORDER BY 1"),
    }
