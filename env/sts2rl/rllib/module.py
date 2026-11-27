"""A baseline RLModule for `Sts2Env`: entity embeddings, pooled state, pointer-style logits.

Every id column gets an embedding table (columns with the same meaning share one: a card is the
same card in the hand, in a pile or in a shop). Each group's rows go through a small MLP and are
pooled into one vector per group; a trunk mixes those into the state vector. Logits are computed
per action segment from the state and, where an action names an entity, that entity's row: the
logit for playing hand card `i` comes from card `i`, the logit for picking option `j` from
option `j`. Illegal actions are masked out before sampling.

Meant as a working starting point, not a tuned architecture.
"""

from __future__ import annotations

from typing import Any, Dict

import torch
from torch import nn

from ray.rllib.core.columns import Columns
from ray.rllib.core.rl_module.apis.value_function_api import ValueFunctionAPI
from ray.rllib.core.rl_module.torch import TorchRLModule
from ray.rllib.utils.torch_utils import FLOAT_MIN

from sts2rl.sim import layout

# Columns that name the same thing under different names.
_SHARED = {"intent_0": "intent", "intent_1": "intent", "intent_2": "intent", "boss": "encounter", "second_boss": "encounter", "choice_pile": "pile"}


def _mlp(inp: int, hidden: int, out: int) -> nn.Sequential:
    return nn.Sequential(nn.Linear(inp, hidden), nn.ReLU(), nn.Linear(hidden, out))


class Sts2RLModule(TorchRLModule, ValueFunctionAPI):
    """`model_config`: `embed_dim` (default 32), `hidden_dim` (default 256)."""

    def setup(self):
        cfg = self.model_config or {}
        embed = cfg.get("embed_dim", 32)
        hidden = cfg.get("hidden_dim", 256)
        lay = layout()
        self._groups = lay["groups"]
        act = lay["actions"]
        self._segments = {name: (first, size) for name, first, size in act["segments"]}
        # No target / an enemy / a teammate (see `layout()["actions"]`).
        self._targets = 1 + act["max_targets"] + act["max_teammates"]

        # One table per meaning; small vocabularies get small embeddings.
        self.tables = nn.ModuleDict()
        self._col_table: dict[tuple[str, str], str] = {}
        for g in self._groups:
            for c in g["ids"]:
                # Prefixed: a bare name like "type" collides with `nn.Module` attributes.
                key = "id_" + _SHARED.get(c["name"], c["name"])
                self._col_table[(g["name"], c["name"])] = key
                if key not in self.tables:
                    self.tables[key] = nn.Embedding(c["vocab"], embed if c["vocab"] > 64 else 8, padding_idx=0)
                elif self.tables[key].num_embeddings < c["vocab"]:
                    raise ValueError(f"shared table {key!r} is too small for {g['name']}.{c['name']}")

        self.rows = nn.ModuleDict()
        for g in self._groups:
            width = sum(self.tables[self._col_table[(g["name"], c["name"])]].embedding_dim for c in g["ids"]) + len(g["feats"])
            self.rows[g["name"]] = _mlp(width, hidden, hidden)
        # Mean and max over each group's rows.
        self.trunk = _mlp(2 * hidden * len(self._groups), hidden, hidden)

        self.flat_head = nn.Linear(hidden, 3 + act["map_cols"])  # end_turn, confirm, skip, travel
        self.card_head = _mlp(2 * hidden, hidden, self._targets)
        self.potion_head = _mlp(2 * hidden, hidden, self._targets + 1)  # use (per target), discard
        self.option_head = _mlp(2 * hidden, hidden, 1)
        self.value_head = _mlp(hidden, hidden, 1)

    # ---- forward

    def _encode(self, obs: Dict[str, Any]):
        """Returns the state vector and the per-row vectors of every group."""
        pooled, rows = [], {}
        for g in self._groups:
            name = g["name"]
            ids = obs[f"{name}_ids"].long()
            feats = obs[f"{name}_feats"].float()
            parts = [self.tables[self._col_table[(name, c["name"])]](ids[..., i]) for i, c in enumerate(g["ids"])]
            h = self.rows[name](torch.cat(parts + [feats], dim=-1))
            # A row is in use if it has any id or its first feature (present / slot) is set.
            used = ((ids > 0).any(dim=-1) | (feats[..., 0] > 0)).unsqueeze(-1)
            h = h * used
            mean = h.sum(dim=-2) / used.sum(dim=-2).clamp(min=1)
            peak = h.masked_fill(~used, float("-inf")).amax(dim=-2)
            peak = torch.where(torch.isfinite(peak), peak, torch.zeros_like(peak))
            pooled += [mean, peak]
            rows[name] = h
        return self.trunk(torch.cat(pooled, dim=-1)), rows

    def _logits(self, state, rows, mask):
        batch = state.shape[:-1]
        n = mask.shape[-1]

        def per_row(head, group):
            h = rows[group]
            return head(torch.cat([h, state.unsqueeze(-2).expand(*h.shape[:-1], state.shape[-1])], dim=-1))

        flat = self.flat_head(state)
        cards = per_row(self.card_head, "hand")
        potions = per_row(self.potion_head, "potions")
        options = per_row(self.option_head, "options").squeeze(-1)
        out = state.new_zeros(*batch, n)

        def put(segment, values):
            first, size = self._segments[segment]
            out[..., first : first + size] = values.reshape(*batch, size)

        put("end_turn", flat[..., 0:1])
        put("confirm", flat[..., 1:2])
        put("skip", flat[..., 2:3])
        put("travel", flat[..., 3:])
        put("play_card", cards)
        put("use_potion", potions[..., : self._targets])
        put("discard_potion", potions[..., self._targets])
        put("select", options)
        return out + torch.clamp(torch.log(mask.float()), min=FLOAT_MIN)

    def _forward(self, batch: Dict[str, Any], **kwargs) -> Dict[str, Any]:
        obs = batch[Columns.OBS]
        state, rows = self._encode(obs)
        return {Columns.ACTION_DIST_INPUTS: self._logits(state, rows, obs["action_mask"]), Columns.EMBEDDINGS: state}

    def compute_values(self, batch: Dict[str, Any], embeddings=None):
        if embeddings is None:
            embeddings, _ = self._encode(batch[Columns.OBS])
        return self.value_head(embeddings).squeeze(-1)
