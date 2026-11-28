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


@pytest.mark.parametrize("view", ["overview", "cards", "relics", "fights", "choices"])
def test_stats_views(client, view):
    r = client.get(f"/api/batches/sample/stats/{view}", params={"tanky": "include"})
    assert r.status_code == 200, r.text
    body = r.json()
    assert body["baseline"]["n"] == 3 and body["loaded"] == 3
    assert "character" in body["facets"]


def test_stats_filters_and_numbers(client):
    inc = {"tanky": "include"}
    all_ = client.get("/api/batches/sample/stats/overview", params=inc).json()
    assert sum(r["n"] for r in all_["by_character"]) == 3
    assert sum(f["ended"] + f["won"] for f in all_["floors"]) == 3
    ch = all_["facets"]["character"][0]
    one = client.get("/api/batches/sample/stats/overview", params={"character": ch, **inc}).json()
    assert one["baseline"]["n"] == 1
    cards = client.get("/api/batches/sample/stats/cards", params=inc).json()["rows"]
    # Every pick of a card reward is one of its offers, and rates stay in [0, 1].
    assert all(r["picked"] <= r["offered"] for r in cards)
    assert all(r["pick_rate"] is None or 0 <= r["pick_rate"] <= 1 for r in cards)
    # Starter cards end up in every final deck that kept them.
    assert any(r["runs_with"] > 0 for r in cards)
    fights = client.get("/api/batches/sample/stats/fights", params=inc).json()["rows"]
    runs = client.get("/api/batches/sample/runs").json()["runs"]
    assert sum(f["fights"] for f in fights) == sum(r["combats"] for r in runs)
    assert sum(f["losses"] for f in fights) == sum(1 for r in runs if r["outcome"] == "defeat" and r["death_encounter"])


def test_stats_pick_up_new_runs(logdir, client):
    assert client.get("/api/batches/sample/stats/overview").json()["loaded"] == 3
    # A run recorded after the first request: its file, then its index line.
    idx = logdir / "sample" / "index.jsonl"
    line = json.loads(idx.read_text().splitlines()[0])
    src = logdir / "sample" / line["file"]
    line["run_id"] = 77
    doc = json.loads(gzip.decompress(src.read_bytes()))
    doc["run_id"] = 77
    (logdir / "sample" / "runs" / "000077.json.gz").write_bytes(gzip.compress(json.dumps(doc).encode()))
    with idx.open("a") as f:
        f.write(json.dumps(line) + "\n")
    assert client.get("/api/batches/sample/stats/overview").json()["loaded"] == 4


def test_unknown_view_is_404(client):
    assert client.get("/api/batches/sample/stats/nope").status_code == 404


def test_occurrences_lead_back_to_runs_and_fights(client):
    cards = client.get("/api/batches/sample/stats/cards", params={"tanky": "include"}).json()["rows"]
    picked = next(r for r in cards if r["picked"] > 0)
    occ = client.get("/api/batches/sample/occurrences", params={"kind": "card", "id": picked["id"], "tanky": "include"}).json()["rows"]
    assert sum(o["picked"] for o in occ) == picked["picked"]
    assert all(isinstance(o["fi"], int) for o in occ)
    fights = client.get("/api/batches/sample/stats/fights", params={"tanky": "include"}).json()["rows"]
    top = fights[0]
    occ = client.get("/api/batches/sample/occurrences", params={"kind": "encounter", "id": top["id"], "tanky": "include"}).json()["rows"]
    assert len(occ) == top["fights"]
    # Each one names a fight that exists in its run, on the floor it says.
    for o in occ:
        doc = client.get(f"/api/batches/sample/runs/{o['run_id']}").json()
        items = doc["floors"][o["fi"]]["items"]
        assert any(it["type"] == "combat" and it["idx"] == o["idx"] for it in items)
    assert client.get("/api/batches/sample/occurrences", params={"kind": "bogus", "id": "x"}).status_code == 400


def test_tanky_runs_are_left_out_of_stats_by_default(client):
    runs = client.get("/api/batches/sample/runs").json()["runs"]
    tanky = sum(r["tanky"] for r in runs)
    assert tanky > 0, "the fixture should have a tanky run"
    assert all(p in ("random", "greedy") for p in {r["policy"] for r in runs})
    b = client.get("/api/batches/sample/stats/overview").json()["baseline"]
    assert b["n"] == len(runs) - tanky and b["tanky"] == 0 and b["tanky_excluded"] == tanky
    b = client.get("/api/batches/sample/stats/overview", params={"tanky": "include"}).json()["baseline"]
    assert b["n"] == len(runs) and b["tanky_excluded"] == 0
    assert client.get("/api/batches/sample/stats/overview", params={"tanky": "only"}).json()["baseline"]["n"] == tanky
    assert client.get("/api/batches/sample/runs", params={"tanky": "exclude"}).json()["total"] == len(runs) - tanky
    assert client.get("/api/batches/sample/stats/overview", params={"tanky": "bogus"}).status_code == 400
