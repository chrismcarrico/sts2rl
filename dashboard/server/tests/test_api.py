import gzip
import json
import shutil
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

from sts2dash.app import create_app
from sts2dash.store import SCHEMA_VERSIONS

FIXTURES = Path(__file__).parent / "fixtures"


@pytest.fixture
def logdir(tmp_path: Path) -> Path:
    for b in ("sample", "coop", "agent"):
        shutil.copytree(FIXTURES / b, tmp_path / b)
    return tmp_path


@pytest.fixture
def client(logdir: Path) -> TestClient:
    return TestClient(create_app(logdir, serve_web=False))


def test_lists_batches(client):
    r = client.get("/api/batches").json()
    names = {b["name"]: b for b in r["batches"]}
    assert set(names) == {"sample", "coop", "agent"}
    assert names["sample"]["runs"] == 3 and names["sample"]["supported"]


def test_ignores_directories_without_a_manifest(logdir, client):
    (logdir / "junk").mkdir()
    assert {b["name"] for b in client.get("/api/batches").json()["batches"]} == {"sample", "coop", "agent"}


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
    assert doc["run_id"] == run_id and doc["schema_version"] in SCHEMA_VERSIONS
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
    r = client.get(f"/api/batches/sample/stats/{view}", params={"augmented": "include"})
    assert r.status_code == 200, r.text
    body = r.json()
    assert body["baseline"]["n"] == 3 and body["loaded"] == 3
    assert "character" in body["facets"]


def test_stats_filters_and_numbers(client):
    inc = {"augmented": "include"}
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
    cards = client.get("/api/batches/sample/stats/cards", params={"augmented": "include"}).json()["rows"]
    picked = next(r for r in cards if r["picked"] > 0)
    occ = client.get("/api/batches/sample/occurrences", params={"kind": "card", "id": picked["id"], "augmented": "include"}).json()["rows"]
    assert sum(o["picked"] for o in occ) == picked["picked"]
    assert all(isinstance(o["fi"], int) for o in occ)
    fights = client.get("/api/batches/sample/stats/fights", params={"augmented": "include"}).json()["rows"]
    top = fights[0]
    occ = client.get("/api/batches/sample/occurrences", params={"kind": "encounter", "id": top["id"], "augmented": "include"}).json()["rows"]
    assert len(occ) == top["fights"]
    # Each one names a fight that exists in its run, on the floor it says.
    for o in occ:
        doc = client.get(f"/api/batches/sample/runs/{o['run_id']}").json()
        items = doc["floors"][o["fi"]]["items"]
        assert any(it["type"] == "combat" and it["idx"] == o["idx"] for it in items)
    assert client.get("/api/batches/sample/occurrences", params={"kind": "bogus", "id": "x"}).status_code == 400


def test_augmented_runs_are_left_out_of_stats_by_default(client):
    runs = client.get("/api/batches/sample/runs").json()["runs"]
    aug = [r for r in runs if r["augmented"]]
    assert aug and all(r["augments"] == ["tanky"] and r["hp_invalid"] for r in aug), "the fixture's mix should have a tanky run"
    assert all(r["policy"] in ("random", "greedy") for r in runs)
    n = len(runs)
    b = client.get("/api/batches/sample/stats/overview").json()
    assert b["baseline"]["n"] == n - len(aug) and b["baseline"]["augmented"] == 0 and b["baseline"]["augmented_excluded"] == len(aug)
    assert b["facets"]["augments"] == ["tanky"]
    b = client.get("/api/batches/sample/stats/overview", params={"augmented": "include"}).json()["baseline"]
    assert b["n"] == n and b["augmented_excluded"] == 0 and b["hp_invalid"] == len(aug)
    assert client.get("/api/batches/sample/stats/overview", params={"augmented": "only"}).json()["baseline"]["n"] == len(aug)
    assert client.get("/api/batches/sample/runs", params={"augmented": "exclude"}).json()["total"] == n - len(aug)
    assert client.get("/api/batches/sample/stats/overview", params={"augmented": "bogus"}).status_code == 400


def test_hp_numbers_ignore_runs_whose_augments_make_hp_meaningless(client):
    # Including augmented runs must not let a 2,000,000 HP pool into HP lost.
    rows = client.get("/api/batches/sample/stats/fights", params={"augmented": "include"}).json()["rows"]
    assert all(r["hp_lost"] is None or r["hp_lost"] < 1000 for r in rows)
    assert all(r["hp_n"] <= r["fights"] for r in rows)


def test_a_batch_of_staged_fights_is_not_emptied_by_default(client):
    runs = client.get("/api/batches/agent/runs").json()["runs"]
    assert runs and all(r["augmented"] and r["augments"] == ["scenario"] and r["policy_kind"] == "agent" for r in runs)
    # Nothing but augmented runs: the default keeps them.
    b = client.get("/api/batches/agent/stats/overview").json()
    assert b["augmented_mode"] == "include" and b["baseline"]["n"] == len(runs)
    # A batch with ordinary runs too leaves them out.
    assert client.get("/api/batches/sample/stats/overview").json()["augmented_mode"] == "exclude"
    fights = client.get("/api/batches/agent/stats/fights").json()["rows"]
    assert sum(f["fights"] for f in fights) == len(runs)


def test_compare_two_batches(client):
    r = client.get("/api/compare/overview", params={"a": "sample", "b": "agent"})
    assert r.status_code == 200
    d = r.json()
    assert d["a"]["batch"] == "sample" and d["b"]["batch"] == "agent"
    # The sample's tanky run is left out by default.
    assert d["a"]["baseline"]["n"] == 2 and d["a"]["baseline"]["augmented_excluded"] == 1
    # The agent batch is staged fights only: its augmented runs are kept.
    assert d["b"]["augmented_mode"] == "include" and d["b"]["baseline"]["n"] == 3
    cards = client.get("/api/compare/cards", params={"a": "sample", "b": "coop"}).json()
    assert cards["a"]["rows"] and cards["b"]["rows"]
    assert client.get("/api/compare/nope", params={"a": "sample", "b": "coop"}).status_code == 404


def test_agent_view(client):
    d = client.get("/api/batches/agent/stats/agent").json()
    assert d["steps"] > 0 and d["valued"] == 0  # the uniform agent has no value estimates
    kinds = {r["kind"]: r for r in d["by_kind"]}
    assert "play" in kinds
    for r in d["by_kind"]:
        # A uniform agent: every legal action as likely, so entropy 1 and p_max = 1/n.
        assert abs(r["entropy"] - 1) < 1e-6
        assert 0 <= r["unlikely_rate"] <= 1
    assert d["values"] == []
    # A scripted batch has nothing to show.
    s = client.get("/api/batches/sample/stats/agent").json()
    assert s["steps"] == 0 and s["by_kind"] == []


def test_agent_steps_extracted():
    from sts2dash.facts import step_row

    f = {"floor": 3, "act": 1}
    st = {"legal": ["a", "b", "c", "d"], "taken": 3, "policy": {"probs": [0.7, 0.1, 0.15, 0.05], "value": 0.4}}
    row = step_row(1, 0, 2, f, "decision", "CardReward", st)
    assert row[:8] == (1, 0, 2, 3, 1, "decision", "CardReward", 4)
    assert row[8] == 0.05 and row[9] == 0.7 and row[10] is False and row[12] == 0.4
    assert 0 < row[11] < 1
    assert step_row(1, 0, 2, f, "fight", "play", {"legal": ["x"], "taken": 0, "policy": {"probs": [1.0]}}) is None
    assert step_row(1, 0, 2, f, "fight", "play", {"legal": ["x", "y"], "taken": 0}) is None


def test_agent_values_follow_outcomes():
    from sts2dash import stats
    from sts2dash.facts import Facts

    f = Facts()
    con = f.con
    # 40 runs: the agent's value is high in the ones it won.
    for rid in range(40):
        won = rid % 2 == 0
        con.execute("INSERT INTO runs VALUES (?, ?, ?, 10, 1, 'ppo', false, [], false, 0, 1, 1, 1, 0)", [rid, "victory" if won else "defeat", won])
        con.execute("INSERT INTO seats VALUES (?, 0, 'Ironclad', ?, 10, 80, 10)", [rid, won])
        for k in range(5):
            v = (0.8 if won else 0.2) + 0.01 * k
            con.execute("INSERT INTO steps VALUES (?, 0, 0, 1, 1, 'fight', 'play', 3, 0.5, 0.5, true, 0.9, ?)", [rid, v])
    d = stats.agent(con, stats.Selection())
    assert d["valued"] == 200
    bins = d["values"]
    assert len(bins) == stats.VALUE_BINS
    assert bins[0]["win_rate"] == 0 and bins[-1]["win_rate"] == 1
    assert all(b["runs"] <= 40 for b in bins)
