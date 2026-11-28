"""`sts2-dash --logdir runlogs`: serve the run dashboard."""

from __future__ import annotations

import argparse
from pathlib import Path

import uvicorn

from .app import WEB_DIST, create_app


def default_logdir() -> Path:
    # dashboard/server/sts2dash -> repository root.
    return Path(__file__).resolve().parents[3] / "runlogs"


def main(argv: list[str] | None = None) -> None:
    ap = argparse.ArgumentParser(prog="sts2-dash", description="Serve the STS2 run dashboard.")
    ap.add_argument("--logdir", type=Path, default=default_logdir(), help="directory of run-log batches (default: runlogs/ at the repository root)")
    ap.add_argument("--host", default="127.0.0.1")
    ap.add_argument("--port", type=int, default=6061)
    ap.add_argument("--dev", action="store_true", help="API only; the web app is served by `npm run dev`")
    a = ap.parse_args(argv)
    app = create_app(a.logdir, serve_web=not a.dev)
    if not a.dev and not WEB_DIST.is_dir():
        print(f"note: {WEB_DIST} is missing; run `npm install && npm run build` in dashboard/web (serving the API only)")
    print(f"sts2-dash: {a.logdir.resolve()} at http://{a.host}:{a.port}/")
    uvicorn.run(app, host=a.host, port=a.port, log_level="warning")


if __name__ == "__main__":
    main()
