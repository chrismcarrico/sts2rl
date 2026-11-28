"""Reading a log directory of run-log batches (written by `sts2-runlog run`).

A batch is a directory with `manifest.json`, `index.jsonl` (one line per finished run) and
`runs/<id>.json.gz`. Everything is read from disk on each call, so batches that are still being
recorded show their new runs on the next request.
"""

from __future__ import annotations

import json
import re
import threading
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import duckdb

from .facts import Facts

# Run-log schema versions this server understands.
SCHEMA_VERSIONS = {3}

_NAME = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")


class NotFound(Exception):
    pass


class Unsupported(Exception):
    pass


# The columns of the runs table: name -> SQL over the index line `j` (a JSON value).
_COLUMNS: dict[str, str] = {
    "run_id": "CAST(j->>'$.run_id' AS UBIGINT)",
    "seed": "j->>'$.seed'",
    "ascension": "CAST(j->>'$.ascension' AS INTEGER)",
    "characters": "CAST(j->'$.characters' AS VARCHAR[])",
    "policy": "j->>'$.policy.name'",
    "policy_kind": "j->>'$.policy.kind'",
    # Augments (test settings): their names, whether there are any, and whether one makes HP
    # incomparable (`affects` contains `hp`).
    "augments": "coalesce(list_transform(CAST(j->'$.augments' AS JSON[]), lambda x: x->>'name'), [])",
    "augmented": "coalesce(json_array_length(j->'$.augments'), 0) > 0",
    "hp_invalid": "coalesce(list_contains(flatten(list_transform(CAST(j->'$.augments' AS JSON[]), lambda x: coalesce(CAST(x->'affects' AS VARCHAR[]), []))), 'hp'), false)",
    "outcome": "j->>'$.summary.outcome'",
    "floor": "CAST(j->>'$.summary.floor' AS INTEGER)",
    "act": "CAST(j->>'$.summary.act' AS INTEGER)",
    "combats": "CAST(j->>'$.summary.combats' AS INTEGER)",
    "combats_won": "CAST(j->>'$.summary.combats_won' AS INTEGER)",
    "bosses_slain": "CAST(j->>'$.summary.bosses_slain' AS INTEGER)",
    "elites_slain": "CAST(j->>'$.summary.elites_slain' AS INTEGER)",
    "steps": "CAST(j->>'$.summary.steps' AS UBIGINT)",
    "death_floor": "CAST(j->>'$.summary.death.floor' AS INTEGER)",
    "death_room": "j->>'$.summary.death.room'",
    "death_encounter": "j->>'$.summary.death.encounter'",
    "death_event": "j->>'$.summary.death.event'",
    "hp": "CAST(j->>'$.summary.players[0].hp' AS INTEGER)",
    "max_hp": "CAST(j->>'$.summary.players[0].max_hp' AS INTEGER)",
    "gold": "CAST(j->>'$.summary.players[0].gold' AS INTEGER)",
    "deck_size": "json_array_length(j->'$.summary.players[0].deck')",
    "relics": "json_array_length(j->'$.summary.players[0].relics')",
    "unported": "COALESCE(json_array_length(j->'$.summary.unported'), 0)",
    "file": "j->>'$.file'",
}

SORTABLE = set(_COLUMNS) - {"characters", "augments", "file"}


@dataclass
class RunFilter:
    outcome: str | None = None
    character: str | None = None
    policy: str | None = None
    ascension: int | None = None
    seed: str | None = None
    # Augmented runs (test settings, see sts2-runlog's augments): `include` (the default here),
    # `exclude` or `only`.
    augmented: str = "include"


def _complete_lines(path: Path) -> list[str]:
    """The lines of `path` that are complete (a writer may be in the middle of the last one)."""
    try:
        data = path.read_bytes()
    except FileNotFoundError:
        return []
    end = data.rfind(b"\n")
    if end < 0:
        return []
    return [line for line in data[:end].decode("utf-8").split("\n") if line.strip()]


class Store:
    def __init__(self, root: Path):
        self.root = Path(root).resolve()
        self._facts: dict[str, Facts] = {}
        self._facts_lock = threading.Lock()

    # ---------------------------------------------------------------- facts

    def facts(self, name: str) -> Facts:
        """The batch's fact tables, with every run written so far loaded."""
        self.check_schema(name)
        d = self.batch_dir(name)
        with self._facts_lock:
            f = self._facts.setdefault(name, Facts())
        ids = [json.loads(line)["run_id"] for line in _complete_lines(d / "index.jsonl")]
        with f.lock:
            f.update(d / "runs", ids)
        return f

    # ---------------------------------------------------------------- batches

    def batch_dir(self, name: str) -> Path:
        if not _NAME.match(name):
            raise NotFound(name)
        d = (self.root / name).resolve()
        if d.parent != self.root or not (d / "manifest.json").is_file():
            raise NotFound(name)
        return d

    def manifest(self, name: str) -> dict[str, Any]:
        return json.loads((self.batch_dir(name) / "manifest.json").read_text())

    def check_schema(self, name: str) -> dict[str, Any]:
        m = self.manifest(name)
        v = m.get("schema_version")
        if v not in SCHEMA_VERSIONS:
            raise Unsupported(
                f"batch {name!r} uses run-log schema {v}; this dashboard reads {sorted(SCHEMA_VERSIONS)}. "
                "Record it again with the current sts2-runlog."
            )
        return m

    def batches(self) -> list[dict[str, Any]]:
        out = []
        if not self.root.is_dir():
            return out
        for d in sorted(self.root.iterdir()):
            mf = d / "manifest.json"
            if not mf.is_file():
                continue
            try:
                m = json.loads(mf.read_text())
            except (OSError, json.JSONDecodeError):
                continue
            index = d / "index.jsonl"
            lines = _complete_lines(index)
            mtimes = [mf.stat().st_mtime] + ([index.stat().st_mtime] if index.exists() else [])
            out.append(
                {
                    "name": d.name,
                    "manifest": m,
                    "runs": len(lines),
                    "updated": max(mtimes),
                    "supported": m.get("schema_version") in SCHEMA_VERSIONS,
                }
            )
        return out

    # ---------------------------------------------------------------- runs

    def runs(
        self,
        name: str,
        flt: RunFilter | None = None,
        sort: str = "run_id",
        desc: bool = False,
        limit: int = 500,
        offset: int = 0,
    ) -> dict[str, Any]:
        """The batch's runs as table rows, filtered and sorted, with the facets to filter by."""
        self.check_schema(name)
        flt = flt or RunFilter()
        if sort not in SORTABLE:
            sort = "run_id"
        lines = _complete_lines(self.batch_dir(name) / "index.jsonl")
        con = duckdb.connect()
        con.execute("CREATE TABLE idx (j JSON)")
        if lines:
            con.executemany("INSERT INTO idx VALUES (?)", [(line,) for line in lines])
        cols = ", ".join(f"{sql} AS {col}" for col, sql in _COLUMNS.items())
        con.execute(f"CREATE VIEW runs AS SELECT {cols} FROM idx")

        where, args = [], []
        if flt.outcome:
            where.append("outcome = ?")
            args.append(flt.outcome)
        if flt.character:
            where.append("list_contains(characters, ?)")
            args.append(flt.character)
        if flt.policy:
            where.append("policy = ?")
            args.append(flt.policy)
        if flt.ascension is not None:
            where.append("ascension = ?")
            args.append(flt.ascension)
        if flt.seed:
            where.append("seed ILIKE ?")
            args.append(f"%{flt.seed}%")
        if flt.augmented == "exclude":
            where.append("NOT augmented")
        elif flt.augmented == "only":
            where.append("augmented")
        cond = f"WHERE {' AND '.join(where)}" if where else ""
        total = con.execute(f"SELECT count(*) FROM runs {cond}", args).fetchone()[0]
        order = f"{sort} {'DESC' if desc else 'ASC'} NULLS LAST, run_id"
        cur = con.execute(f"SELECT * FROM runs {cond} ORDER BY {order} LIMIT ? OFFSET ?", args + [limit, offset])
        names = [d[0] for d in cur.description]
        rows = [dict(zip(names, r)) for r in cur.fetchall()]

        def facet(sql: str) -> list[Any]:
            return [r[0] for r in con.execute(sql).fetchall() if r[0] is not None]

        # Display names for where runs ended, from the fact tables (built on first use).
        names = {}
        try:
            fx = self.facts(name)
            with fx.lock:
                names = {(k, i): n for k, i, n in fx.con.execute("SELECT kind, id, name FROM name WHERE kind IN ('encounter', 'event')").fetchall()}
        except (OSError, ValueError, KeyError, duckdb.Error):
            pass  # names are a nicety; the table works without them
        for r in rows:
            r["death_name"] = names.get(("encounter", r["death_encounter"])) or names.get(("event", r["death_event"]))

        facets = {
            "outcome": facet("SELECT DISTINCT outcome FROM runs ORDER BY 1"),
            "character": facet("SELECT DISTINCT unnest(characters) FROM runs ORDER BY 1"),
            "policy": facet("SELECT DISTINCT policy FROM runs ORDER BY 1"),
            "ascension": facet("SELECT DISTINCT ascension FROM runs ORDER BY 1"),
            "augments": facet("SELECT DISTINCT unnest(augments) FROM runs ORDER BY 1"),
        }
        con.close()
        return {"total": total, "count": len(lines), "runs": rows, "facets": facets}

    def run_file(self, name: str, run_id: int) -> Path:
        self.check_schema(name)
        d = self.batch_dir(name)
        p = (d / "runs" / f"{run_id:06d}.json.gz").resolve()
        if p.parent != d / "runs" or not p.is_file():
            raise NotFound(f"{name}/{run_id}")
        return p
