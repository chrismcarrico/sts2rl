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
    # Augmented runs (test settings, not ways of playing): `exclude` (the default), `include` or
    # `only`. HP numbers always leave out runs whose augments make HP incomparable.
    augmented: str = "exclude"

    def cte(self) -> tuple[str, list[Any]]:
        where, args = [], []
        if self.augmented == "exclude":
            where.append("NOT r.augmented")
        elif self.augmented == "only":
            where.append("r.augmented")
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
            "sel AS (SELECT s.run_id, s.seat, s.character, r.victory, r.floor, r.act, r.augmented, r.hp_invalid, r.policy "
            f"FROM seats s JOIN runs r USING (run_id) {cond})"
        )
        return sql, args


def _rows(con: duckdb.DuckDBPyConnection, sql: str, args: list[Any]) -> list[dict[str, Any]]:
    cur = con.execute(sql, args)
    names = [d[0] for d in cur.description]
    return [dict(zip(names, r)) for r in cur.fetchall()]


def resolve_augmented(con, value: str) -> str:
    """`auto`: augmented runs are left out when the batch also has ordinary runs, and kept when
    it has nothing else (a batch of staged fights)."""
    if value != "auto":
        return value
    has_ordinary = con.execute("SELECT count(*) FROM runs WHERE NOT augmented").fetchone()[0] > 0
    return "exclude" if has_ordinary else "include"


def baseline(con, sel: Selection) -> dict[str, Any]:
    cte, args = sel.cte()
    out = _rows(
        con,
        f"WITH {cte} SELECT count(*) AS n, avg(victory::INTEGER) AS win_rate, avg(floor) AS avg_floor, "
        "count(*) FILTER (WHERE augmented) AS augmented, count(*) FILTER (WHERE hp_invalid) AS hp_invalid FROM sel",
        args,
    )[0]
    # How many augmented player-runs the filter left out.
    other = Selection(sel.character, sel.policy, sel.ascension, sel.players, augmented="only")
    cte2, args2 = other.cte()
    out["augmented_excluded"] = con.execute(f"WITH {cte2} SELECT count(*) FROM sel", args2).fetchone()[0] if sel.augmented == "exclude" else 0
    return out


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
           avg(f.hp_start - f.hp_end) FILTER (WHERE NOT sel.hp_invalid) AS hp_lost,
           avg((f.hp_start - f.hp_end) / nullif(f.max_hp, 0)) FILTER (WHERE NOT sel.hp_invalid) AS hp_lost_pct,
           count(*) FILTER (WHERE NOT sel.hp_invalid) AS hp_n,
           -- Unblocked damage taken means the same whatever the HP pool: every run counts.
           avg(f.damage_taken) AS damage_taken,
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
               avg(o.picked::INTEGER) FILTER (WHERE NOT sel.hp_invalid AND o.hp < 0.5 * o.max_hp) AS pick_rate_low_hp,
               count(*) FILTER (WHERE NOT sel.hp_invalid AND o.hp < 0.5 * o.max_hp) AS offered_low_hp
        FROM offers o JOIN sel USING (run_id, seat) WHERE o.decision = 'Map' GROUP BY 1 ORDER BY offered DESC""",
        args,
    )
    # Rest-site picks by HP when deciding (runs whose augments make HP meaningless are left out).
    rest = _rows(
        con,
        f"""WITH {cte}
        SELECT least(3, floor(4.0 * o.hp / nullif(o.max_hp, 0)))::INTEGER AS bucket, o.option_id AS id, count(*) AS picked
        FROM offers o JOIN sel USING (run_id, seat)
        WHERE o.decision = 'RestSite' AND o.picked AND NOT sel.hp_invalid GROUP BY 1, 2 ORDER BY 1, 3 DESC""",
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


def occurrences(con, sel: Selection, kind: str, id: str) -> dict[str, Any]:
    """The runs (or fights) behind one row of the cards, relics or fights view."""
    cte, args = sel.cte()
    if kind == "encounter":
        rows = _rows(
            con,
            f"""WITH {cte}
            SELECT f.run_id, f.seat, sel.character, f.idx, f.fi, f.floor, f.result, f.rounds,
                   CASE WHEN sel.hp_invalid THEN NULL ELSE f.hp_start - f.hp_end END AS hp_lost, f.damage_dealt,
                   sel.victory, sel.floor AS run_floor
            FROM fights f JOIN sel USING (run_id, seat) WHERE f.encounter = ?
            ORDER BY (f.result = 'loss') DESC, hp_lost DESC NULLS LAST, f.run_id LIMIT 500""",
            args + [id],
        )
        return {"kind": kind, "id": id, "rows": rows}
    if kind not in ("card", "relic"):
        raise ValueError(kind)
    offer_kinds = "('card', 'shop_card')" if kind == "card" else "('relic', 'shop_relic', 'event_relic')"
    rows = _rows(
        con,
        f"""WITH {cte},
        off AS (SELECT o.run_id, o.seat, count(*) AS offered, count(*) FILTER (WHERE o.picked) AS picked,
                       min(o.fi) FILTER (WHERE o.picked) AS first_pick_fi, min(o.floor) FILTER (WHERE o.picked) AS first_pick_floor,
                       min(o.fi) AS first_offer_fi
                FROM offers o JOIN sel USING (run_id, seat)
                WHERE o.option_id = ? AND o.option_kind IN {offer_kinds} GROUP BY 1, 2),
        fin AS (SELECT DISTINCT run_id, seat, true AS in_final FROM items WHERE what = ? AND id = ?),
        src AS (SELECT run_id, seat, sum(triggers) AS triggers, sum(damage) AS damage, sum(block) AS block
                FROM sources WHERE kind = ? AND id = ? GROUP BY 1, 2),
        runs_ AS (SELECT run_id, seat FROM off UNION SELECT run_id, seat FROM fin UNION SELECT run_id, seat FROM src)
        SELECT r.run_id, r.seat, sel.character, sel.victory, sel.floor AS run_floor,
               coalesce(off.offered, 0) AS offered, coalesce(off.picked, 0) AS picked, off.first_pick_floor,
               coalesce(off.first_pick_fi, off.first_offer_fi, 0) AS fi,
               coalesce(fin.in_final, false) AS in_final, coalesce(src.triggers, 0) AS triggers,
               coalesce(src.damage, 0) AS damage, coalesce(src.block, 0) AS block
        FROM runs_ r JOIN sel USING (run_id, seat) LEFT JOIN off USING (run_id, seat) LEFT JOIN fin USING (run_id, seat)
             LEFT JOIN src USING (run_id, seat)
        ORDER BY picked DESC, in_final DESC, damage DESC, r.run_id LIMIT 500""",
        args + [id, kind, id, kind, id],
    )
    return {"kind": kind, "id": id, "rows": rows}


# A step "against" the policy: it took an action it gave less than this probability.
UNLIKELY = 0.1
VALUE_BINS = 10


def agent(con, sel: Selection) -> dict[str, Any]:
    """What the agent thought: how sure it is by decision kind, how often it took an action it rated
    unlikely, and whether its value estimates track how runs went. Only steps with a choice count."""
    cte, args = sel.cte()
    have = con.execute(f"WITH {cte} SELECT count(*), count(st.value) FROM steps st JOIN sel USING (run_id, seat)", args).fetchone()
    out: dict[str, Any] = {"baseline": baseline(con, sel), "steps": have[0], "valued": have[1], "unlikely": UNLIKELY}
    if not have[0]:
        return {**out, "by_kind": [], "values": [], "examples": []}
    out["by_kind"] = _rows(
        con,
        f"""WITH {cte}
        SELECT st.place, st.kind, count(*) AS n, count(DISTINCT (st.run_id, st.seat)) AS runs,
               median(st.p_max) AS p_max_median, avg(st.entropy) AS entropy, avg(st.n_legal) AS n_legal,
               avg(st.top::INTEGER) AS top_rate,
               avg((st.p_taken < {UNLIKELY})::INTEGER) AS unlikely_rate,
               avg((st.p_taken < {UNLIKELY / 2})::INTEGER) AS very_unlikely_rate
        FROM steps st JOIN sel USING (run_id, seat) WHERE st.p_taken IS NOT NULL
        GROUP BY 1, 2 ORDER BY n DESC""",
        args,
    )
    # Value estimates in deciles (over the selection, per act: values drift along a run), with
    # how the runs went. Steps of one run are not independent: `runs` is the sample size to trust.
    out["values"] = _rows(
        con,
        f"""WITH {cte},
        v AS (SELECT st.act, st.value, st.run_id, st.seat, sel.victory, sel.floor AS run_floor,
                     ntile({VALUE_BINS}) OVER (PARTITION BY st.act ORDER BY st.value) AS bin
              FROM steps st JOIN sel USING (run_id, seat) WHERE st.value IS NOT NULL)
        SELECT act, bin, count(*) AS n, count(DISTINCT (run_id, seat)) AS runs, min(value) AS lo, max(value) AS hi,
               avg(value) AS value, avg(victory::INTEGER) AS win_rate, avg(run_floor) AS run_floor
        FROM v GROUP BY 1, 2 ORDER BY 1, 2""",
        args,
    )
    out["examples"] = _rows(
        con,
        f"""WITH {cte}
        SELECT st.run_id, st.seat, st.fi, st.floor, st.place, st.kind, st.p_taken, st.p_max, st.n_legal, sel.victory
        FROM steps st JOIN sel USING (run_id, seat) WHERE st.p_taken < {UNLIKELY}
        ORDER BY st.p_taken, st.run_id, st.fi LIMIT 60""",
        args,
    )
    return out


VIEWS = {"overview": overview, "cards": cards, "relics": relics, "fights": fights, "choices": choices, "agent": agent}


def facets(con) -> dict[str, list[Any]]:
    one = lambda sql: [r[0] for r in con.execute(sql).fetchall() if r[0] is not None]  # noqa: E731
    return {
        "character": one("SELECT DISTINCT character FROM seats ORDER BY 1"),
        "policy": one("SELECT DISTINCT policy FROM runs ORDER BY 1"),
        "ascension": one("SELECT DISTINCT ascension FROM runs ORDER BY 1"),
        "players": one("SELECT DISTINCT players FROM runs ORDER BY 1"),
        "augments": one("SELECT DISTINCT unnest(augments) FROM runs ORDER BY 1"),
    }
