#!/usr/bin/env python3
"""Review gate for one porting package: `cargo xtask gate <pkg> [--base <git-ref>] [--no-build]`.

Checks: only owned files changed, no stubs left, forbidden patterns, hook parity with the C#,
RNG call-site parity per stream, then builds and runs the package's tests.
Exit status is non-zero if a hard check fails; soft findings are listed for lead review.
"""
import os, re, subprocess, sys
from portlib import *

args = sys.argv[1:]
if not args:
    print(__doc__)
    sys.exit(2)
pkg = args[0]
base = args[args.index("--base") + 1] if "--base" in args else None
files = package_files(pkg)
helpers = helper_files(pkg)
tname = "pkg_" + pkg.replace("-", "_")
allowed = set(files) | set(helpers) | {f"crates/sts2/tests/{tname}.rs", f"port/notes/{pkg}.md", f"port/core_requests/{pkg}.md"}
hard, soft = [], []

# ---- 1. ownership of changes
if base:
    # Compare against the fork point so later commits on the base branch do not count.
    fork = subprocess.run(["git", "merge-base", base, "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip() or base
    out = subprocess.run(["git", "diff", "--name-only", fork], cwd=ROOT, capture_output=True, text=True).stdout.split()
    out += subprocess.run(["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True).stdout.split()
    for f in sorted(set(out)):
        rel = f[len("game/"):] if f.startswith("game/") else f
        if rel not in allowed and not rel.startswith(f"crates/sts2/tests/{tname}/"):
            hard.append(f"changed a file outside the package: {rel}")

# ---- 2/3. per-file checks
STREAMS = ["UpFront", "Shuffle", "UnknownMapPoint", "CombatCardGeneration", "CombatPotionGeneration", "CombatCardSelection",
           "CombatEnergyCosts", "CombatTargets", "MonsterAi", "Niche", "CombatOrbGeneration", "TreasureRoomRelics", "Rewards", "Shops",
           "Transformations"]
RUST_STREAM = {"CombatOrbGeneration": "CombatOrbs"}
counts = {"done": 0, "blocked": 0, "stub": 0}
for path in files:
    text = open(os.path.join(ROOT, path)).read()
    st = status_of(path)
    counts[st] = counts.get(st, 0) + 1
    if st == "stub":
        hard.append(f"still a stub: {path}")
        continue
    cut = text.find("#[allow(unused_imports)]")
    header, body = text[:cut], text[cut:]
    cs = "\n".join(l[3:] for l in header.split("\n") if l.startswith("// "))
    if st == "blocked":
        if "BLOCKED(core)" not in body:
            hard.append(f"blocked without a BLOCKED(core) marker: {path}")
        soft.append(f"blocked: {path}")
    code = re.sub(r"//.*", "", body)
    for pat, why in [(r"\bHashMap\b|\bHashSet\b|\bBTreeMap\b", "hash/tree map (iteration order must match .NET; use Vec or SlotSet)"),
                     (r"\brand::|thread_rng|SystemTime|Instant::", "non-deterministic source"),
                     (r"\bunsafe\b", "unsafe code")]:
        if re.search(pat, code):
            hard.append(f"{path}: forbidden pattern: {why}")
    if re.search(r"\bf64\b", code) and "double" not in cs:
        soft.append(f"{path}: uses f64 but the C# has no double")
    if re.search(r"\bf32\b", code) and not re.search(r"\bfloat\b|\df\b", cs):
        soft.append(f"{path}: uses f32 but the C# has no float")
    # hook parity
    m = re.search(r"Hooks overridden in C#: (.*)", header)
    hooks = [h.strip() for h in m.group(1).split(",")] if m else []
    for m2 in re.finditer(r"Hooks inherited from \w+: (.*)", header):
        hooks += [h.strip() for h in m2.group(1).split(",")]
    for h in hooks:
        if not re.search(r"fn %s\b" % snake(h), body) and f"DROPPED({h})" not in body and f"INHERITED({h})" not in body:
            hard.append(f"{path}: C# hook {h} has no `fn {snake(h)}` and no `// DROPPED({h}): reason` marker")
    # rng parity
    for s in STREAMS:
        n_cs = len(re.findall(r"Rng\.%s\b" % s, cs))
        n_rs = len(re.findall(r"Stream::%s\b" % RUST_STREAM.get(s, s), code))
        if n_cs != n_rs:
            soft.append(f"{path}: RNG stream {s}: {n_cs} use(s) in C#, {n_rs} in Rust")
    # leftover placeholders
    if re.search(r"\btodo!|\bunimplemented!", code):
        hard.append(f"{path}: todo!/unimplemented! left in code")
    if "fn ported(&self) -> bool" in body and st == "done":
        hard.append(f"{path}: marked done but still overrides ported() -> false")

# ---- 4. build + tests
built = True
if "--no-build" not in args:
    env = dict(os.environ)
    test = os.path.join(ROOT, "crates", "sts2", "tests", tname + ".rs")
    if not os.path.exists(test):
        hard.append(f"missing test file crates/sts2/tests/{tname}.rs")
    else:
        r = subprocess.run(["cargo", "test", "-q", "-p", "sts2", "--test", tname], cwd=ROOT, env=env, capture_output=True, text=True)
        if r.returncode != 0:
            built = False
            hard.append("build or tests failed:\n" + (r.stdout + r.stderr)[-3000:])
        else:
            m = re.search(r"test result: \w+\. (\d+) passed", r.stdout)
            print(f"tests: {m.group(1) if m else '?'} passed")

print(f"package {pkg}: {len(files)} files  " + "  ".join(f"{k}:{v}" for k, v in sorted(counts.items())))
for s in soft:
    print("  note:", s)
for h in hard:
    print("  FAIL:", h)
print("GATE", "FAILED" if hard else "PASSED", f"({len(hard)} failure(s), {len(soft)} note(s))")
sys.exit(1 if hard else 0)
