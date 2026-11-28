import gzip
import json
import shutil
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

from sts2dash.app import create_app

FIXTURES = Path(__file__).parent / "fixtures"


@pytest.fixture
def logdir(tmp_path: Path) -> Path:
    for b in ("sample", "coop"):
        shutil.copytree(FIXTURES / b, tmp_path / b)
    return tmp_path


@pytest.fixture
def client(logdir: Path) -> TestClient:
    return TestClient(create_app(logdir, serve_web=False))


def test_lists_batches(client):
    r = client.get("/api/batches").json()
    names = {b["name"]: b for b in r["batches"]}
    assert set(names) == {"sample", "coop"}
    assert names["sample"]["runs"] == 3 and names["sample"]["supported"]


def test_ignores_directories_without_a_manifest(logdir, client):
    (logdir / "junk").mkdir()
    assert {b["name"] for b in client.get("/api/batches").json()["batches"]} == {"sample", "coop"}


def test_runs_table_sorts_and_filters(client):
    r = client.get("/api/batches/sample/runs", params={"sort": "floor", "desc": True}).json()
    assert r["total"] == 3
    floors = [x["floor"] for x in r["runs"]]
    assert floors == sorted(floors, reverse=True)
    assert set(r["facets"]["outcome"]) == {"victory", "defeat"}
    won = client.get("/api/batches/sample/runs", params={"outcome": "victory"}).json()
    assert won["total"] == 1 and won["runs"][0]["outcome"] == "victory"
    assert won["runs"][0]["death_floor"] is None
    lost = client.get("/api/batches/sample/runs", params={"outcome": "defeat"}).json()
    assert all(x["death_floor"] is not None for x in lost["runs"])
    ch = r["runs"][0]["characters"][0]
    assert all(ch in x["characters"] for x in client.get("/api/batches/sample/runs", params={"character": ch}).json()["runs"])


def test_unknown_sort_column_falls_back(client):
    r = client.get("/api/batches/sample/runs", params={"sort": "1; DROP TABLE idx"})
    assert r.status_code == 200
    ids = [x["run_id"] for x in r.json()["runs"]]
    assert ids == sorted(ids)


def test_run_document_is_passed_through_gzipped(logdir, client):
    run_id = client.get("/api/batches/sample/runs").json()["runs"][0]["run_id"]
    r = client.get(f"/api/batches/sample/runs/{run_id}")
    assert r.status_code == 200
    assert r.headers["content-encoding"] == "gzip"
    doc = r.json()  # decompressed by the client, like a browser does
    assert doc["run_id"] == run_id and doc["schema_version"] == 2
    on_disk = json.loads(gzip.decompress((logdir / "sample" / "runs" / f"{run_id:06d}.json.gz").read_bytes()))
    assert doc == on_disk


def test_missing_and_escaping_paths_are_404(client):
    assert client.get("/api/batches/nope/runs").status_code == 404
    assert client.get("/api/batches/sample/runs/999").status_code == 404
    assert client.get("/api/batches/..%2F..%2Fetc/runs").status_code == 404
    assert client.get("/api/batches/.hidden/runs").status_code == 404


def test_old_schema_is_refused_with_a_message(logdir, client):
    m = json.loads((logdir / "sample" / "manifest.json").read_text())
    m["schema_version"] = 1
    (logdir / "sample" / "manifest.json").write_text(json.dumps(m))
    r = client.get("/api/batches/sample/runs")
    assert r.status_code == 409 and "schema 1" in r.json()["detail"]
    assert not {b["name"]: b for b in client.get("/api/batches").json()["batches"]}["sample"]["supported"]


def test_runs_written_later_show_up_and_partial_lines_are_skipped(logdir, client):
    idx = logdir / "sample" / "index.jsonl"
    lines = idx.read_text().splitlines()
    extra = json.loads(lines[0])
    extra["run_id"] = 99
    # A complete new line, then the start of another one a writer has not finished.
    with idx.open("a") as f:
        f.write(json.dumps(extra) + "\n" + '{"run_id": 100, "summ')
    r = client.get("/api/batches/sample/runs").json()
    assert r["total"] == 4 and 99 in [x["run_id"] for x in r["runs"]]
    assert {b["name"]: b for b in client.get("/api/batches").json()["batches"]}["sample"]["runs"] == 4
