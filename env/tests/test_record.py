"""Recording episodes as run logs (`sts2rl.record`) with what the policy thought."""

import gzip
import json
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

from sts2rl.gym_env import Sts2Env
from sts2rl.record import RunRecorder

EXAMPLES = Path(__file__).resolve().parents[1] / "examples"


def steps_of(doc):
    """Every recorded step as (step info, is a fight action)."""
    for f in doc["floors"]:
        for it in f["items"]:
            if it["type"] == "decision":
                yield from ((s, False) for s in it["steps"])
            elif it["type"] == "combat":
                yield from ((a, True) for a in it["actions"])
            else:
                yield it, False


def play(env, rec, episodes, rng):
    for ep in range(episodes):
        obs, _ = env.reset(seed=ep)
        done = env.sim.done
        while not done:
            mask = obs["action_mask"].astype(np.float64)
            probs = mask / mask.sum()
            rec.act(env.sim, probs, value=0.25)
            obs, _, terminated, truncated, _ = env.step(int(rng.choice(len(probs), p=probs)))
            done = terminated or truncated


def docs(path: Path):
    return [json.loads(gzip.decompress(f.read_bytes())) for f in sorted((path / "runs").glob("*.json.gz"))]


@pytest.mark.parametrize("mode", ["run", "combat"])
def test_episodes_are_recorded_with_policy_outputs(tmp_path, mode):
    rec = RunRecorder(tmp_path, f"t-{mode}", {"name": "uniform", "kind": "agent"}, runs=2)
    env = Sts2Env({"mode": mode})
    env.recorder = rec
    play(env, rec, 2, np.random.default_rng(1))
    assert rec.close() == 2
    manifest = json.loads((tmp_path / f"t-{mode}" / "manifest.json").read_text())
    assert manifest["status"]["finished"] and manifest["status"]["completed"] == 2
    assert len((tmp_path / f"t-{mode}" / "index.jsonl").read_text().splitlines()) == 2
    for d in docs(tmp_path / f"t-{mode}"):
        assert d["policy"]["kind"] == "agent"
        steps = list(steps_of(d))
        # Every engine step is filed once, and the action list has them all.
        assert sorted(s["step"] for s, _ in steps) == list(range(d["summary"]["steps"]))
        assert len(d["actions"]) == d["summary"]["steps"] > 0
        chosen = [s for s, _ in steps if s.get("policy")]
        assert chosen, "the policy's steps carry its view"
        for s in chosen:
            p = s["policy"]["probs"]
            assert len(p) == len(s["legal"]) and abs(sum(p) - 1) < 1e-4
            assert s["policy"]["value"] == pytest.approx(0.25)
        if mode == "combat":
            assert [a["name"] for a in d["augments"]] == ["scenario"]
            assert d["augments"][0]["affects"] == ["run"] and "encounter" in d["augments"][0]["params"]
            assert len(d["floors"]) == 1 and d["acts"] == []
            fight = next(it for it in d["floors"][0]["items"] if it["type"] == "combat")
            assert {"victory": "win", "defeat": "loss"}.get(d["summary"]["outcome"]) == fight["result"]
        else:
            assert "augments" not in d


def test_reward_functions_still_get_events_while_recording(tmp_path):
    seen = []

    def reward(info):
        seen.append(len(info.events or []))
        return 0.0

    reward.needs_events = True
    rec = RunRecorder(tmp_path, "t-events", {"name": "uniform", "kind": "agent"})
    env = Sts2Env({"mode": "combat", "reward_fn": reward})
    env.recorder = rec
    play(env, rec, 1, np.random.default_rng(2))
    rec.close()
    assert sum(seen) > 0, "events reach the reward function"
    # And the recording has them too.
    d = docs(tmp_path / "t-events")[0]
    assert any(a["events"] for s, fight in steps_of(d) if fight for a in [s])


def test_a_reset_mid_episode_writes_the_run_cut_short(tmp_path):
    rec = RunRecorder(tmp_path, "t-cut", {"name": "uniform", "kind": "agent"})
    env = Sts2Env({"mode": "run"})
    env.recorder = rec
    obs, _ = env.reset(seed=0)
    mask = obs["action_mask"]
    env.step(int(np.flatnonzero(mask)[0]))
    env.reset(seed=1)
    rec.end(env.sim)
    assert rec.close() == 2
    assert docs(tmp_path / "t-cut")[0]["summary"]["outcome"] == "truncated"


def test_record_agent_script_with_the_random_agent(tmp_path):
    out = subprocess.run(
        [sys.executable, str(EXAMPLES / "record_agent.py"), "--random", "--mode", "combat", "--runs", "3", "--out", str(tmp_path), "--name", "s"],
        capture_output=True,
        text=True,
        check=True,
    )
    assert "3 runs" in out.stdout
    d = docs(tmp_path / "s")
    assert len(d) == 3 and d[0]["policy"]["name"] == "uniform" and d[0]["policy"]["details"]["mode"] == "combat"


def player_of(doc):
    """Every recorded step as (player, step info)."""
    for f in doc["floors"]:
        for it in f["items"]:
            if it["type"] == "decision":
                yield from ((it["player"], s) for s in it["steps"])
            elif it["type"] == "combat":
                yield from ((a["player"], a) for a in it["actions"])
            else:
                yield it["player"], it


@pytest.mark.parametrize("mode", ["run", "combat"])
def test_coop_episodes_record_each_players_policy_outputs(tmp_path, mode):
    from sts2rl.ma_env import Sts2MultiAgentEnv

    rec = RunRecorder(tmp_path, f"c-{mode}", {"name": "uniform", "kind": "agent"}, runs=2, players=2)
    env = Sts2MultiAgentEnv({"mode": mode, "players": 2, "max_steps": 300})
    env.recorder = rec
    rng = np.random.default_rng(3)
    for ep in range(2):
        obs, _ = env.reset(seed=ep)
        while obs:
            ((aid, o),) = obs.items()
            seat = int(aid[1:])
            mask = o["action_mask"].astype(np.float64)
            # A value that says whose step it was.
            rec.act(env.sim, mask / mask.sum(), value=float(seat), player=seat)
            obs, _, terms, truncs, _ = env.step({aid: int(rng.choice(len(mask), p=mask / mask.sum()))})
            if terms["__all__"] or truncs["__all__"]:
                break
    assert rec.close() == 2
    seats = set()
    for d in docs(tmp_path / f"c-{mode}"):
        assert len(d["characters"]) == 2
        for player, s in player_of(d):
            if s.get("policy"):
                assert s["policy"]["value"] == player, "the output went to another player's step"
                seats.add(player)
    assert seats == {0, 1}


def test_a_policy_output_for_a_missing_player_is_refused():
    from sts2rl.sim import Sts2Sim

    sim = Sts2Sim()
    sim.reset("WAIT", ascension=0, characters=["Ironclad", "Silent"])
    with pytest.raises(Exception):
        sim.native.set_policy_output(None, 1.0, None, 5)


def test_record_agent_script_plays_coop(tmp_path):
    out = subprocess.run(
        [sys.executable, str(EXAMPLES / "record_agent.py"), "--random", "--players", "2", "--mode", "combat", "--runs", "2", "--out", str(tmp_path), "--name", "c"],
        capture_output=True,
        text=True,
        check=True,
    )
    assert "2 runs" in out.stdout
    d = docs(tmp_path / "c")
    assert len(d) == 2 and len(d[0]["characters"]) == 2
    assert json.loads((tmp_path / "c" / "manifest.json").read_text())["spec"]["players"] == 2
    assert {p for doc in d for p, s in player_of(doc) if s.get("policy")} == {0, 1}
