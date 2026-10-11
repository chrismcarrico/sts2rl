#!/usr/bin/env python3
"""Creates the content crates with one stub file per model class.

Each stub embeds the decompiled C# (as line comments) for side-by-side porting and carries a
`// PORT-STATUS: stub` marker. Files whose marker is anything else are never overwritten.
Also (re)writes each crate's lib.rs with the module list and `register()`.
Run via `cargo xtask scaffold`.
"""
import json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = os.path.join(os.path.dirname(ROOT), ".reference")
SRC = os.path.join(REF, "src")
CRATES = os.path.join(ROOT, "crates")
D = json.load(open(os.path.join(REF, "defs.json")))


def snake(name):
    s = re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()
    kw = {"break", "loop", "continue", "match", "type", "impl", "move", "ref", "self", "static", "struct", "enum", "fn", "mod", "use", "box", "final", "virtual", "override", "yield", "try", "macro", "abstract", "become", "do", "priv", "typeof", "unsized", "where", "while", "for", "if", "else", "in", "let", "loop", "return", "true", "false", "const", "crate", "dyn", "extern", "pub", "super", "trait", "unsafe", "as", "async", "await"}
    return s + "_" if s in kw else s


def csharp(path):
    try:
        text = open(os.path.join(REF, path), encoding="utf-8-sig").read()
    except OSError:
        return "// (C# source not found)\n"
    out = []
    for line in text.splitlines():
        t = line.strip()
        if not t or t.startswith("using ") or t.startswith("///"):
            continue
        out.append("// " + line.replace("\t", "    ").rstrip())
    return "\n".join(out) + "\n"


CARD_CRATE = {
    "IroncladCardPool": "ironclad", "SilentCardPool": "silent", "DefectCardPool": "defect",
    "NecrobinderCardPool": "necrobinder", "RegentCardPool": "regent",
}

OWNERSHIP = json.load(open(os.path.join(ROOT, "port", "ownership.json")))
OWNER = {(kind, cls): pkg for pkg, kinds in OWNERSHIP.items() for kind, classes in kinds.items() for cls in classes}

# crate -> list of (subdir, kind, class)
plan = {}


def add(crate, sub, kind, cls):
    plan.setdefault(crate, []).append((sub, kind, cls))


for k, v in D["cards"].items():
    pool = (v.get("pools") or [None])[0]
    add("sts2-content-cards-" + CARD_CRATE.get(pool, "shared"), "", "card", k)
for k in D["powers"]:
    add("sts2-content-powers", "", "power", k)
for k in D["relics"]:
    add("sts2-content-relics", "", "relic", k)
for k in D["monsters"]:
    add("sts2-content-monsters", "monsters", "monster", k)
for k in D["encounters"]:
    add("sts2-content-monsters", "encounters", "encounter", k)
for k in D["potions"]:
    add("sts2-content-misc", "potions", "potion", k)
for k in D["enchantments"]:
    add("sts2-content-misc", "enchantments", "enchantment", k)
for k in D["afflictions"]:
    add("sts2-content-misc", "afflictions", "affliction", k)
for k in D["orbs"]:
    add("sts2-content-misc", "orbs", "orb", k)
D["events"] = json.load(open(os.path.join(ROOT, "port", "events.json")))
for k in D["events"]:
    add("sts2-content-events", "", "event", k)

KIND = {
    # kind: (defs category, id enum, me type, behaviour trait, registry method, extra impl body)
    "card": ("cards", "CardId", "CardUid", "CardBehavior", "card", ""),
    "power": ("powers", "PowerId", "PowerRef", "PowerBehavior", "power", ""),
    "relic": ("relics", "RelicId", "RelicRef", "RelicBehavior", "relic", ""),
    "potion": ("potions", "PotionId", "PotionRef", "PotionBehavior", "potion", ""),
    "enchantment": ("enchantments", "EnchantmentId", "CardUid", "EnchantmentBehavior", "enchantment", ""),
    "affliction": ("afflictions", "AfflictionId", "CardUid", "AfflictionBehavior", "affliction", ""),
    "orb": ("orbs", "OrbId", "OrbRef", "OrbBehavior", "orb",
            "    fn passive_val(&self, _g: &Game, _orb: &OrbInst) -> Dec {\n        Dec::ZERO\n    }\n    fn evoke_val(&self, _g: &Game, _orb: &OrbInst) -> Dec {\n        Dec::ZERO\n    }\n"),
    "monster": ("monsters", "MonsterId", "CreatureId", "MonsterBehavior", "monster",
                "    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {\n        sts2_core::monster::unported_graph()\n    }\n"),
    "event": ("events", "EventId", None, "EventBehavior", "event",
              "    fn run(&self, cx: &mut Cx) -> R {\n        event::finish(cx, \"UNPORTED\")\n    }\n"),
    "encounter": ("encounters", "EncounterId", None, "EncounterBehavior", "encounter",
                  "    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {\n        Vec::new()\n    }\n"),
}


def stub(kind, cls):
    cat, _, me, trait, _, extra = KIND[kind]
    d = D[cat][cls]
    hooks = d.get("hooks") or []
    inherited = d.get("inherited_hooks") or {}
    o = ["// PORT-STATUS: stub", f"//! `{cls}` ({kind}). C# source: `{d.get('file', '?')}`", "//"]
    if hooks:
        o.append("// Hooks overridden in C#: " + ", ".join(hooks))
    for base, hs in inherited.items():
        o.append(f"// Hooks inherited from {base}: " + ", ".join(hs))
    others = [x for x in d.get("other_overrides") or [] if x not in ("ExtraHoverTips", "CanonicalVars", "Title", "Description")]
    if others:
        o.append("// Other overrides: " + ", ".join(others))
    o.append("//")
    o.append(csharp(d.get("file", "")).rstrip())
    o.append("")
    o.append("#[allow(unused_imports)]")
    o.append("use sts2_core::prelude::*;")
    o.append("")
    o.append(f"pub struct {cls};")
    o.append("")
    if me:
        o.append(f"impl Hooks<{me}> for {cls} {{}}")
        o.append("")
    o.append(f"impl {trait} for {cls} {{")
    o.append("    fn ported(&self) -> bool {\n        false\n    }")
    if extra:
        o.append(extra.rstrip("\n"))
    o.append("}")
    return "\n".join(o) + "\n"


def write_if_changed(path, text):
    old = open(path).read() if os.path.exists(path) else None
    if old != text:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        open(path, "w").write(text)
        return True
    return False


created = kept = 0
for crate, items in sorted(plan.items()):
    cdir = os.path.join(CRATES, crate)
    write_if_changed(os.path.join(cdir, "Cargo.toml"),
                     f'[package]\nname = "{crate}"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\nsts2-core = {{ path = "../sts2-core" }}\n')
    subs = sorted(set(s for s, _, _ in items))
    lib = ["// @generated by tools/scaffold.py. Do not edit.", "#![allow(clippy::all)]", ""]
    reg_lines = []
    for sub in subs:
        mods = sorted((snake(c), k, c) for s, k, c in items if s == sub)
        if sub:
            lib.append(f"pub mod {sub} {{")
        for m, k, c in mods:
            lib.append(("    " if sub else "") + f"pub mod {m};")
            idenum, method = KIND[k][1], KIND[k][4]
            modpath = f"{sub}::{m}" if sub else m
            reg_lines.append(f"    r.{method}(sts2_core::gen::{idenum}::{c}, &{modpath}::{c});")
            path = os.path.join(cdir, "src", sub, m + ".rs")
            if os.path.exists(path):
                head = open(path).readline()
                if "PORT-STATUS: stub" not in head:
                    kept += 1
                    continue
            if write_if_changed(path, stub(k, c)):
                created += 1
        if sub:
            lib.append("}")
    # One helper module per porting package that owns files in this crate.
    pkgs = sorted({OWNER[(k, c)] for _, k, c in items})
    lib.append("")
    for pkg in pkgs:
        hm = "helpers_" + pkg.replace("-", "_")
        lib.append(f"pub mod {hm};")
        hp = os.path.join(cdir, "src", hm + ".rs")
        if not os.path.exists(hp):
            write_if_changed(hp, f"//! Helpers shared by the `{pkg}` package's classes in this crate (owned by that package).\n\n#[allow(unused_imports)]\nuse sts2_core::prelude::*;\n\n/// Extra registrations (custom stun moves, ...).\npub fn register(_r: &mut Registry) {{}}\n")
        reg_lines.append(f"    {hm}::register(r);")
    lib.append("")
    lib.append("/// Registers this crate's content.")
    lib.append("pub fn register(r: &mut sts2_core::registry::Registry) {")
    lib.extend(reg_lines)
    lib.append("}")
    write_if_changed(os.path.join(cdir, "src", "lib.rs"), "\n".join(lib) + "\n")
print(f"scaffold: wrote {created} stub(s), kept {kept} ported file(s) in {len(plan)} crate(s)")
