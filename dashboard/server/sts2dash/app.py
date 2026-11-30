"""The HTTP API, and the built web app."""

from __future__ import annotations

from pathlib import Path

from fastapi import FastAPI, HTTPException, Query
from fastapi.responses import FileResponse, JSONResponse

from . import stats
from .store import NotFound, RunFilter, Store, Unsupported

# The web app's build output (`npm run build` in dashboard/web).
WEB_DIST = Path(__file__).resolve().parents[2] / "web" / "dist"


def _augmented(v: str) -> str:
    if v not in ("auto", "exclude", "include", "only"):
        raise HTTPException(400, "augmented is auto, exclude, include or only")
    return v


def create_app(logdir: Path, serve_web: bool = True) -> FastAPI:
    store = Store(logdir)
    app = FastAPI(title="sts2-dash", docs_url="/api/docs", openapi_url="/api/openapi.json")

    @app.exception_handler(NotFound)
    async def _not_found(_req, exc: NotFound):
        return JSONResponse({"detail": f"not found: {exc}"}, status_code=404)

    @app.exception_handler(Unsupported)
    async def _unsupported(_req, exc: Unsupported):
        return JSONResponse({"detail": str(exc)}, status_code=409)

    @app.get("/api/batches")
    def batches():
        return {"logdir": str(store.root), "batches": store.batches()}

    @app.get("/api/batches/{batch}")
    def batch(batch: str):
        return {"name": batch, "manifest": store.manifest(batch)}

    @app.get("/api/batches/{batch}/runs")
    def runs(
        batch: str,
        outcome: str | None = None,
        character: str | None = None,
        policy: str | None = None,
        ascension: int | None = None,
        seed: str | None = None,
        augmented: str = "include",
        sort: str = "run_id",
        desc: bool = False,
        limit: int = Query(500, ge=1, le=5000),
        offset: int = Query(0, ge=0),
    ):
        flt = RunFilter(outcome=outcome, character=character, policy=policy, ascension=ascension, seed=seed, augmented=_augmented(augmented))
        return store.runs(batch, flt, sort=sort, desc=desc, limit=limit, offset=offset)

    @app.get("/api/batches/{batch}/occurrences")
    def batch_occurrences(
        batch: str,
        kind: str,
        id: str,
        character: str | None = None,
        policy: str | None = None,
        ascension: int | None = None,
        players: int | None = None,
        augmented: str = "auto",
    ):
        if kind not in ("card", "relic", "encounter"):
            raise HTTPException(400, "kind is card, relic or encounter")
        f = store.facts(batch)
        with f.lock:
            sel = stats.Selection(character, policy, ascension, players, augmented=stats.resolve_augmented(f.con, _augmented(augmented)))
            return stats.occurrences(f.con, sel, kind, id)

    @app.get("/api/batches/{batch}/stats/{view}")
    def batch_stats(
        batch: str,
        view: str,
        character: str | None = None,
        policy: str | None = None,
        ascension: int | None = None,
        players: int | None = None,
        augmented: str = "auto",
    ):
        fn = stats.VIEWS.get(view)
        if fn is None:
            raise HTTPException(404, f"no view {view!r}; one of {sorted(stats.VIEWS)}")
        f = store.facts(batch)
        with f.lock:
            sel = stats.Selection(character, policy, ascension, players, augmented=stats.resolve_augmented(f.con, _augmented(augmented)))
            out = fn(f.con, sel)
            out["facets"] = stats.facets(f.con)
            out["augmented_mode"] = sel.augmented
        out["loaded"] = len(f.loaded)
        return out

    @app.get("/api/compare/{view}")
    def compare(
        view: str,
        a: str,
        b: str,
        character: str | None = None,
        ascension: int | None = None,
        players: int | None = None,
        augmented: str = "auto",
    ):
        """One stats view of two batches with the same filters (the policy filter is left out:
        comparing two policies is the point). The client joins the rows."""
        fn = stats.VIEWS.get(view)
        if fn is None:
            raise HTTPException(404, f"no view {view!r}; one of {sorted(stats.VIEWS)}")
        out: dict = {"view": view}
        for side, name in (("a", a), ("b", b)):
            f = store.facts(name)
            with f.lock:
                sel = stats.Selection(character, None, ascension, players, augmented=stats.resolve_augmented(f.con, _augmented(augmented)))
                res = fn(f.con, sel)
                res["facets"] = stats.facets(f.con)
                res["augmented_mode"] = sel.augmented
            res["batch"] = name
            res["loaded"] = len(f.loaded)
            out[side] = res
        return out

    @app.get("/api/batches/{batch}/runs/{run_id}")
    def run(batch: str, run_id: int):
        # The gzipped document goes out as is; the browser decompresses it.
        return FileResponse(
            store.run_file(batch, run_id),
            media_type="application/json",
            headers={"Content-Encoding": "gzip", "Cache-Control": "no-cache"},
        )

    if serve_web and WEB_DIST.is_dir():
        index = WEB_DIST / "index.html"

        @app.get("/{path:path}", include_in_schema=False)
        def web(path: str):
            if path.startswith("api/"):
                raise HTTPException(404)
            f = (WEB_DIST / path).resolve()
            if path and f.is_file() and WEB_DIST in f.parents:
                return FileResponse(f)
            # Client-side routes all load the app.
            return FileResponse(index, headers={"Cache-Control": "no-cache"})

    return app
