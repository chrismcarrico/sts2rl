"""RLlib (new API stack) pieces for `Sts2Env`."""

import os

# Under `uv run`, Ray starts its workers through `uv run` as well, which stalls on this project
# (each worker would sync and build it). Workers use the driver's interpreter instead. Ray reads
# this when it is first imported, so import `sts2rl.rllib` before `ray` (or set it yourself).
os.environ.setdefault("RAY_ENABLE_UV_RUN_RUNTIME_ENV", "0")

from sts2rl.rllib.module import Sts2RLModule  # noqa: E402
from sts2rl.rllib.ppo import build_config, build_ma_config  # noqa: E402

__all__ = ["Sts2RLModule", "build_config", "build_ma_config"]
