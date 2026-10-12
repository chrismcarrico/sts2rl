import os

# See `sts2rl/rllib/__init__.py`: must be set before anything imports ray.
os.environ.setdefault("RAY_ENABLE_UV_RUN_RUNTIME_ENV", "0")
