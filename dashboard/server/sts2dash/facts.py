"""Flat tables extracted from run documents, for questions across many runs.

Each run document becomes rows in a few tables (see `TABLES`). Extraction is per run and
idempotent, so a batch that is still recording only costs the new runs. Tables are DuckDB
tables in memory, one database per batch (`Facts`).

Card ids in `offers`, `items` and `sources` are base ids (`Bash`, not `Bash+`); `upgraded` says
whether the card was upgraded.
"""

from __future__ import annotations

import gzip
import json
import math
import os
import tempfile
import threading
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from typing import Any

import duckdb

# name -> column definitions. Every table has `run_id` first.
TABLES: dict[str, str] = {
    "runs": "run_id UBIGINT, outcome VARCHAR, victory BOOLEAN, floor INTEGER, act INTEGER, policy VARCHAR, "
    "augmented BOOLEAN, augments VARCHAR[], hp_invalid BOOLEAN, ascension INTEGER, players INTEGER, combats INTEGER, combats_won INTEGER, unported INTEGER",
    "seats": "run_id UBIGINT, seat INTEGER, character VARCHAR, alive BOOLEAN, hp INTEGER, max_hp INTEGER, deck_size INTEGER",
    # Every option of every decision, picked or not.
    "offers": "run_id UBIGINT, d INTEGER, seat INTEGER, fi INTEGER, floor INTEGER, act INTEGER, decision VARCHAR, option_kind VARCHAR, "
    "option_id VARCHAR, upgraded BOOLEAN, picked BOOLEAN, skipped BOOLEAN, cost INTEGER, hp INTEGER, max_hp INTEGER, gold INTEGER",
    # The final deck, relics and potions.
    "items": "run_id UBIGINT, seat INTEGER, what VARCHAR, id VARCHAR, upgraded BOOLEAN",
    # What each source did over the run (summed over its fights).
    "sources": "run_id UBIGINT, seat INTEGER, kind VARCHAR, id VARCHAR, damage BIGINT, damage_to_players BIGINT, "
    "block BIGINT, heal BIGINT, kills INTEGER, triggers INTEGER, modified INTEGER",
    "fights": "run_id UBIGINT, idx INTEGER, seat INTEGER, fi INTEGER, floor INTEGER, act INTEGER, encounter VARCHAR, room VARCHAR, "
    "result VARCHAR, rounds INTEGER, hp_start INTEGER, hp_end INTEGER, max_hp INTEGER, damage_dealt BIGINT, damage_taken BIGINT",
    "floors": "run_id UBIGINT, i INTEGER, seat INTEGER, floor INTEGER, act INTEGER, room VARCHAR, point VARCHAR, "
    "hp_enter INTEGER, hp_exit INTEGER, max_hp INTEGER, gold_enter INTEGER, gold_exit INTEGER",
    # Every agent step with a choice (two or more legal actions) and the policy's view of it:
    # `kind` is the decision kind or, in a fight, the action taken (`play`, `end_turn`, ...).
    # `entropy` is normalised by log(n_legal), so 1 is uniform.
    "steps": "run_id UBIGINT, seat INTEGER, fi INTEGER, floor INTEGER, act INTEGER, place VARCHAR, kind VARCHAR, n_legal INTEGER, "
    "p_taken DOUBLE, p_max DOUBLE, top BOOLEAN, entropy DOUBLE, value DOUBLE",
    # Display names from the glossaries.
    "names": "run_id UBIGINT, kind VARCHAR, id VARCHAR, name VARCHAR, text VARCHAR, rarity VARCHAR, card_type VARCHAR",
}

# name -> {column: type}
_COLUMNS: dict[str, dict[str, str]] = {t: dict(c.strip().split(" ", 1) for c in cols.split(",")) for t, cols in TABLES.items()}

_GLOSSARY_KIND = {
    "cards": "card",
    "relics": "relic",
    "potions": "potion",
    "powers": "power",
    "orbs": "orb",
    "monsters": "monster",
    "encounters": "encounter",
    "events": "event",
    "characters": "character",
    "enchantments": "enchantment",
    "afflictions": "affliction",
}

_CARD_OPTIONS = {"card", "shop_card"}


def base_card(key: str) -> tuple[str, bool]:
    """`Bash+` -> (`Bash`, True)."""
    i = key.find("+")
    return (key, False) if i < 0 else (key[:i], True)


def step_row(rid: int, seat: int, fi: int, f: dict, place: str, kind: str, st: dict) -> tuple | None:
    """A `steps` row for a step the policy chose among several actions, else None."""
    pol = st.get("policy")
    n = len(st["legal"])
    if not pol or n < 2:
        return None
    probs = pol.get("probs")
    value = pol.get("value")
    p_taken = p_max = entropy = None
    top = None
    if probs and len(probs) == n:
        p_taken = float(probs[st["taken"]])
        p_max = float(max(probs))
        top = p_taken >= p_max
        entropy = -sum(p * math.log(p) for p in probs if p > 0) / math.log(n)
    if p_taken is None and value is None:
        return None
    return (rid, seat, fi, f["floor"], f["act"], place, kind, n, p_taken, p_max, top, entropy, value)


def extract(doc: dict[str, Any]) -> dict[str, list[tuple]]:
    """The rows one run contributes to each table."""
    rid = doc["run_id"]
    s = doc["summary"]
    augs = doc.get("augments", [])
    hp_invalid = any("hp" in a.get("affects", []) for a in augs)
    out: dict[str, list[tuple]] = {t: [] for t in TABLES}
    out["runs"].append(
        (rid, s["outcome"], s["outcome"] == "victory", s["floor"], s["act"], doc["policy"]["name"], bool(augs), [a["name"] for a in augs], hp_invalid,
         doc["ascension"], len(doc["characters"]), s["combats"], s["combats_won"], len(s.get("unported", [])))
    )
    for p in s["players"]:
        seat = p["seat"]
        out["seats"].append((rid, seat, p["character"], p["alive"], p["hp"], p["max_hp"], len(p["deck"])))
        for c in p["deck"]:
            b, up = base_card(c["key"])
            out["items"].append((rid, seat, "card", b, up))
        for r in p["relics"]:
            out["items"].append((rid, seat, "relic", r["key"], False))
        for x in p["potions"]:
            if x:
                out["items"].append((rid, seat, "potion", x, False))
        for st in p.get("sources", []):
            sid = base_card(st["id"])[0] if st["kind"] == "card" else st["id"]
            out["sources"].append(
                (rid, seat, st["kind"], sid, st.get("damage", 0), st.get("damage_to_players", 0), st.get("block", 0),
                 st.get("heal", 0), st.get("kills", 0), st.get("triggers", 0), st.get("modified", 0))
            )
    d = 0  # decision index within the run
    for i, f in enumerate(doc["floors"]):
        for e, x in zip(f["enter"], f["exit"]):
            out["floors"].append(
                (rid, i, e["seat"], f["floor"], f["act"], f["room"], f.get("point"), e["hp"], x["hp"], x["max_hp"], e["gold"], x["gold"])
            )
        for it in f["items"]:
            if it["type"] == "decision":
                for st in it["steps"]:
                    if (row := step_row(rid, it["player"], i, f, "decision", it["kind"], st)) is not None:
                        out["steps"].append(row)
                d += 1
                picked = set(it["picked"])
                for k, o in enumerate(it["options"]):
                    oid = o.get("id")
                    okind = o["kind"]
                    up = False
                    if okind == "event_option" and o.get("relic"):
                        # An event option that grants a relic is a relic offer.
                        okind, oid = "event_relic", o["relic"]
                    elif okind in _CARD_OPTIONS and oid:
                        oid, up = base_card(oid)
                    elif o["kind"] == "skip":
                        oid = "Skip"
                    elif oid is None:
                        oid = o.get("relic") or o["label"]
                    out["offers"].append(
                        (rid, d, it["player"], i, f["floor"], f["act"], it["kind"], okind, oid, up, k in picked,
                         it["skipped"], o.get("cost"), it["hp"], it["max_hp"], it["gold"])
                    )
            elif it["type"] == "combat":
                for a in it["actions"]:
                    if (row := step_row(rid, a["player"], i, f, "fight", a["kind"], a)) is not None:
                        out["steps"].append(row)
                for p in it["players"]:
                    out["fights"].append(
                        (rid, it["idx"], p["seat"], i, f["floor"], f["act"], it.get("encounter"), it["room"], it["result"],
                         it["rounds"], p["hp_start"], p["hp_end"], p["max_hp"], p["damage_dealt"], p["damage_taken"])
                    )
    for cat, kind in _GLOSSARY_KIND.items():
        for k, e in doc["glossary"].get(cat, {}).items():
            if kind == "card":
                k, up = base_card(k)
                if up:
                    continue
            out["names"].append((rid, kind, k, e["name"], e.get("text"), e.get("rarity"), e.get("kind")))
    return out


def extract_file(path: str) -> dict[str, list[tuple]]:
    with gzip.open(path) as f:
        return extract(json.loads(f.read()))


class Facts:
    """The tables of one batch, filled from its run files as they appear."""

    def __init__(self) -> None:
        self.con = duckdb.connect()
        for t, cols in TABLES.items():
            self.con.execute(f"CREATE TABLE {t} ({cols})")
        self.loaded: set[int] = set()
        self.lock = threading.Lock()

    def update(self, runs_dir: Path, run_ids: list[int]) -> int:
        """Loads the runs not loaded yet; returns how many were added."""
        new = [r for r in run_ids if r not in self.loaded]
        if not new:
            return 0
        paths = [str(runs_dir / f"{r:06d}.json.gz") for r in new]
        if len(paths) >= 64 and (os.cpu_count() or 1) > 1:
            with ProcessPoolExecutor(max_workers=min(8, os.cpu_count() or 1)) as ex:
                parts = list(ex.map(extract_file, paths, chunksize=8))
        else:
            parts = [extract_file(p) for p in paths]
        # Bulk load through newline-delimited JSON (row-by-row inserts are ~100x slower).
        with tempfile.TemporaryDirectory(prefix="sts2dash-") as tmp:
            for t, cols in _COLUMNS.items():
                rows = [r for part in parts for r in part[t]]
                if not rows:
                    continue
                path = os.path.join(tmp, f"{t}.jsonl")
                names = list(cols)
                with open(path, "w") as f:
                    for r in rows:
                        f.write(json.dumps(dict(zip(names, r))))
                        f.write("\n")
                spec = "{" + ", ".join(f"'{c}': '{ty}'" for c, ty in cols.items()) + "}"
                self.con.execute(f"INSERT INTO {t} SELECT * FROM read_json(?, format='newline_delimited', columns={spec})", [path])
        self.loaded.update(new)
        # Names: one row per (kind, id), whichever run named it first.
        self.con.execute(
            "CREATE OR REPLACE TABLE name AS SELECT kind, id, any_value(name) AS name, any_value(text) AS text, "
            "any_value(rarity) AS rarity, any_value(card_type) AS card_type FROM names GROUP BY kind, id"
        )
        return len(new)
