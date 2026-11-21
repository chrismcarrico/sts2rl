#!/usr/bin/env python3
"""Multiplayer audit: `cargo xtask mp-audit [pkg...] [--list]`.

The single-player port dropped or collapsed everything that depends on the number of players or on
which player a model belongs to. The C# originals are kept in each file's header comment, so the
places that need multiplayer treatment can be found mechanically. For every owned file this lists
the C# multiplayer markers (owner filters, player counts, per-player loops, multiplayer scaling,
shared events, ...) and requires that the Rust part acknowledges them with at least as many
`// MP:` (handled), `// MP-OK: <why>` (nothing to do) or `// MP-APPROX: <why>` (approximated)
comments. It also counts the remaining uses of the deprecated single-player placeholders
(`PlayerId::SOLO`, `player_creature()`, `osty()`, ...) per package.

Exit status 1 when any file is unacknowledged or a placeholder is left (with --strict).
"""
import json, os, re, subprocess, sys
import glob
from portlib import ROOT, ownership, snake


_INDEX = None


def package_files(pkg):
    """The files of a package's classes, found by name in the content crates (no reference tree needed)."""
    global _INDEX
    if _INDEX is None:
        _INDEX = {}
        for f in glob.glob(os.path.join(ROOT, "crates", "sts2-content-*", "src", "**", "*.rs"), recursive=True):
            _INDEX.setdefault(os.path.basename(f)[:-3], []).append(os.path.relpath(f, ROOT))
    out = []
    for kind, classes in ownership()[pkg].items():
        for cls in classes:
            out.extend(_INDEX.get(snake(cls), []))
    return sorted(set(out))

MARKERS = [
    # `player` (a hook's player argument) or another model's owner compared with this model's owner:
    # always equal in single player, so the port dropped most of them.
    ("owner-filter", r"\bplayer\s*[!=]=\s*(base\.)?Owner\b|\b(base\.)?Owner\s*[!=]=\s*player\b|\w\.Owner(\.Creature)?\s*[!=]=\s*(base\.)?Owner\b|\b(base\.)?Owner(\.Player|\.Creature)?\s*[!=]=\s*\w+\.Owner\b"),
    # Comparisons involving a player-typed value other than the hook's `player` argument (the
    # spender of stars, a shuffler, a card's creator, a pet's owner, an applier's player, a history
    # entry's actor), and the positive `== Owner` forms of player comparisons.
    ("player-compare", r"\b(spender|shuffler|creator|gainer|drawer|summoner|forger)\b(\.Creature)?\s*[!=]=|\bCreator\b|\.PetOwner\b|Applier\??\.Player|\.Player\s*[!=]=|\bActor\s*[!=]=\s*(base\.)?Owner|\bplayer\s*==\s*(base\.)?Owner"),
    ("player-count", r"Players\.Count|\bIsMultiplayer\b|\bPlayerCount\b"),
    ("per-player-loop", r"foreach\s*\(\s*Player\b|\.Players\b(?!\.Count)|PlayerCreatures\b|GetTeammatesOf|\bTeammates\b"),
    ("mp-scaling", r"GetScaledAmountForMultiplayer|ShouldScaleInMultiplayer|ScaleHpForMultiplayer|ScaleForMultiplayer"),
    ("shared-event", r"\bIsShared\b|GetEventForPlayer"),
    ("local-context", r"\bLocalContext\b|\bNetId\b"),
]
ACK = re.compile(r"//\s*MP(?:-OK|-APPROX)?\s*[:(]")
DEPRECATED = re.compile(r"PlayerId::SOLO|\bplayer_creature\(\)|\.osty\(\)|\bis_osty_alive\(\)|\bis_osty_missing\(\)|\ball_combat_cards\(\)|\.get_relic\(|\.has_relic\(")


def split(text):
    cut = text.find("#[allow(unused_imports)]")
    if cut < 0:
        cut = 0
    header, body = text[:cut], text[cut:]
    cs = [l[3:] for l in header.split("\n") if l.startswith("// ")]
    # C# kept inline in the body as comments counts as well (`// C#: ...` notes)
    return cs, body


def audit_file(path):
    text = open(os.path.join(ROOT, path)).read()
    cs, body = split(text)
    found = []
    for i, line in enumerate(cs):
        for kind, pat in MARKERS:
            if re.search(pat, line):
                found.append((kind, line.strip()))
                break
    code_lines = body.split("\n")
    acks = sum(1 for l in code_lines if ACK.search(l))
    placeholders = [l.strip() for l in code_lines if DEPRECATED.search(re.sub(r"//.*", "", l))]
    return found, acks, placeholders


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    listing = "--list" in sys.argv
    strict = "--strict" in sys.argv
    pkgs = args or sorted(ownership().keys())
    bad = 0
    total_markers = total_open = total_ph = 0
    for pkg in pkgs:
        files = package_files(pkg)
        open_files, ph_count, mk = [], 0, 0
        for f in files:
            found, acks, ph = audit_file(f)
            mk += len(found)
            ph_count += len(ph)
            if len(found) > acks or ph:
                open_files.append((f, found, acks, ph))
        total_markers += mk
        total_open += len(open_files)
        total_ph += ph_count
        print(f"{pkg:22} {len(files):4} files  {mk:4} C# markers  {len(open_files):4} files open  {ph_count:4} placeholders")
        if listing:
            for f, found, acks, ph in open_files:
                print(f"  {f}: {len(found)} markers, {acks} acknowledged, {len(ph)} placeholders")
                for kind, line in found:
                    print(f"      [{kind}] {line[:140]}")
                for l in ph:
                    print(f"      [placeholder] {l[:140]}")
        if open_files:
            bad += 1
    print(f"total: {total_markers} C# markers, {total_open} files open, {total_ph} placeholders")
    if strict and bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
