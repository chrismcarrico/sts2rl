"""Shared helpers for the porting tools."""
import json, os, re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.path.dirname(ROOT)
CRATES = os.path.join(ROOT, "crates")
CARD_CRATE = {"ironclad", "silent", "defect", "necrobinder", "regent"}


def snake(name):
    s = re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "_", name).lower()
    kw = {"break", "loop", "continue", "match", "type", "impl", "move", "ref", "self", "static", "struct", "enum", "fn", "mod", "use", "box", "final", "virtual", "override", "yield", "try", "macro", "abstract", "become", "do", "priv", "typeof", "unsized", "where", "while", "for", "if", "else", "in", "let", "return", "true", "false", "const", "crate", "dyn", "extern", "pub", "super", "trait", "unsafe", "as", "async", "await"}
    return s + "_" if s in kw else s


def ownership():
    return json.load(open(os.path.join(ROOT, "port", "ownership.json")))


def defs():
    return json.load(open(os.path.join(REPO, ".reference", "defs.json")))


_D = None


def card_crate(cls):
    global _D
    if _D is None:
        _D = defs()
    pool = (_D["cards"][cls].get("pools") or [None])[0] or ""
    name = pool.replace("CardPool", "").lower()
    return "sts2-content-cards-" + (name if name in CARD_CRATE else "shared")


def path_of(kind, cls):
    """Repo-relative path (from game/) of a class's file."""
    m = snake(cls)
    if kind == "card":
        return f"crates/{card_crate(cls)}/src/{m}.rs"
    if kind == "power":
        return f"crates/sts2-content-powers/src/{m}.rs"
    if kind == "relic":
        return f"crates/sts2-content-relics/src/{m}.rs"
    if kind == "monster":
        return f"crates/sts2-content-monsters/src/monsters/{m}.rs"
    if kind == "event":
        return f"crates/sts2-content-events/src/{m}.rs"
    if kind == "encounter":
        return f"crates/sts2-content-monsters/src/encounters/{m}.rs"
    sub = {"potion": "potions", "enchantment": "enchantments", "affliction": "afflictions", "orb": "orbs"}[kind]
    return f"crates/sts2-content-misc/src/{sub}/{m}.rs"


def package_files(pkg):
    own = ownership()[pkg]
    return sorted(path_of(kind, cls) for kind, classes in own.items() for cls in classes)


def helper_files(pkg):
    crates = sorted({p.split("/")[1] for p in package_files(pkg)})
    return [f"crates/{c}/src/helpers_{pkg.replace('-', '_')}.rs" for c in crates]


def status_of(path):
    try:
        head = open(os.path.join(ROOT, path)).readline()
    except OSError:
        return "missing"
    m = re.match(r"// PORT-STATUS: (\w+)", head)
    return m.group(1) if m else "unknown"
