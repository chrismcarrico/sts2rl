#!/usr/bin/env python3
"""Copies the English localization tables the TUI needs into crates/sts2-tui/assets/loc/.

Usage: python3 tools/gen_loc.py [REFERENCE_LOC_DIR]

The source is the game's `localization/eng` directory (gitignored reference data); the output is
committed so the TUI builds without it. Tables are written minified with sorted keys.
"""
import json
import os
import sys

TABLES = [
    "cards", "relics", "powers", "potions", "monsters", "encounters", "events", "ancients",
    "enchantments", "afflictions", "orbs", "characters", "card_keywords", "intents",
    "static_hover_tips", "acts", "ascension", "map", "rest_site_ui", "merchant_room",
    "gameplay_ui", "card_selection", "card_reward_ui", "game_over_screen", "combat_messages",
]

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_SRC = "/home/cmcarrico/Source/sts2rl/.reference/pck/localization/eng"
DST = os.path.join(HERE, "..", "crates", "sts2-tui", "assets", "loc")


def main():
    src = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_SRC
    os.makedirs(DST, exist_ok=True)
    total = 0
    for t in TABLES:
        with open(os.path.join(src, t + ".json"), encoding="utf-8") as f:
            table = json.load(f)
        table = {k: v for k, v in table.items() if isinstance(v, str)}
        total += len(table)
        with open(os.path.join(DST, t + ".json"), "w", encoding="utf-8") as f:
            json.dump(table, f, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            f.write("\n")
    print(f"wrote {len(TABLES)} tables, {total} strings to {os.path.normpath(DST)}")


if __name__ == "__main__":
    main()
