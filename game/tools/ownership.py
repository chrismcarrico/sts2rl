#!/usr/bin/env python3
"""Assigns every content class to exactly one porting package -> port/ownership.json.

A power belongs to the package that is its only referrer (a character's cards, an act's
monsters, ...); powers referenced from several packages go to `powers-shared`.
Run via `cargo xtask ownership` (before scaffold).
"""
import json, os, re, collections

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = os.path.join(os.path.dirname(ROOT), ".reference")
D = json.load(open(os.path.join(REF, "defs.json")))


def src(d):
    try:
        return open(os.path.join(REF, d.get("file", "")), encoding="utf-8-sig").read()
    except OSError:
        return ""


CHAR_POOLS = {"IroncladCardPool": "ironclad", "SilentCardPool": "silent", "DefectCardPool": "defect",
              "NecrobinderCardPool": "necrobinder", "RegentCardPool": "regent"}
CHAR_RELIC_POOLS = {"IroncladRelicPool": "ironclad", "SilentRelicPool": "silent", "DefectRelicPool": "defect",
                    "NecrobinderRelicPool": "necrobinder", "RegentRelicPool": "regent"}
CHAR_POTION_POOLS = {"IroncladPotionPool": "ironclad", "SilentPotionPool": "silent", "DefectPotionPool": "defect",
                     "NecrobinderPotionPool": "necrobinder", "RegentPotionPool": "regent"}
ACT_PKG = {"Overgrowth": "monsters-overgrowth", "Underdocks": "monsters-underdocks", "Hive": "monsters-hive", "Glory": "monsters-glory"}

own = {}  # (kind, class) -> package

for k, v in D["cards"].items():
    pool = (v.get("pools") or [None])[0]
    own[("card", k)] = CHAR_POOLS.get(pool, "cards-shared")

# relics: character pools; the rest split by rarity and by whether they touch the run layer
RUN_HOOK_RE = re.compile(r"AfterObtained|RestSite|Merchant|Reward|Map|Gold|AfterRoomEntered|AddedToDeck|Potion|Treasure|Event|Ancient")
for k, v in D["relics"].items():
    pools = v.get("pools") or []
    pkg = next((CHAR_RELIC_POOLS[p] for p in pools if p in CHAR_RELIC_POOLS), None)
    if pkg is None:
        if v.get("rarity") in ("Ancient", "Event", "None"):
            pkg = "relics-event-a" if k[0].upper() < "N" else "relics-event-b"
        else:
            names = " ".join((v.get("hooks") or []) + (v.get("other_overrides") or []))
            pkg = "relics-run" if RUN_HOOK_RE.search(names) else "relics-combat"
    own[("relic", k)] = pkg

for k, v in D["potions"].items():
    pools = v.get("pools") or []
    own[("potion", k)] = next((CHAR_POTION_POOLS[p] for p in pools if p in CHAR_POTION_POOLS), "misc")
for k in D["enchantments"]:
    own[("enchantment", k)] = "misc"
for k in D["afflictions"]:
    own[("affliction", k)] = "misc"
for k in D["orbs"]:
    own[("orb", k)] = "defect"

# events: ancients and the bespoke ones together, the rest split alphabetically
EV = json.load(open(os.path.join(ROOT, "port", "events.json")))
BESPOKE = {"TheArchitect", "CrystalSphere", "FakeMerchant", "Trial", "TinkerTime", "EndlessConveyor"}
for k, v in EV.items():
    if v["base"] != "EventModel" or k in BESPOKE:
        own[("event", k)] = "events-ancient"
    else:
        own[("event", k)] = "events-a" if k[0].upper() < "M" else "events-b"

# encounters by act; monsters by the first act that uses them
enc_pkg = {}
for k, v in D["encounters"].items():
    acts = v.get("acts") or []
    enc_pkg[k] = ACT_PKG[acts[0]] if acts else "monsters-misc"
    own[("encounter", k)] = enc_pkg[k]
mon_pkgs = collections.defaultdict(list)
for k, v in D["encounters"].items():
    text = src(v)
    for m in D["monsters"]:
        if re.search(r"\b%s\b" % re.escape(m), text):
            mon_pkgs[m].append(enc_pkg[k])
order = list(ACT_PKG.values()) + ["monsters-misc"]
changed = True
mon_own = {}
for m in D["monsters"]:
    if mon_pkgs[m]:
        mon_own[m] = min(mon_pkgs[m], key=order.index)
# monsters only referenced by other monsters (summons, segments) follow their referrer
for _ in range(4):
    for m, v in D["monsters"].items():
        if m in mon_own:
            continue
        for o, ov in D["monsters"].items():
            if o != m and o in mon_own and re.search(r"\b%s\b" % re.escape(m), src(ov)):
                mon_own[m] = mon_own[o]
                break
for m in D["monsters"]:
    pkg = mon_own.get(m, "monsters-misc")
    if m == "Osty":
        pkg = "necrobinder"
    own[("monster", m)] = pkg

# powers: by referrers
texts = {}
for kind, cat in [("card", "cards"), ("relic", "relics"), ("potion", "potions"), ("monster", "monsters"), ("enchantment", "enchantments"),
                  ("affliction", "afflictions"), ("orb", "orbs"), ("encounter", "encounters")]:
    for k, v in D[cat].items():
        texts[(kind, k)] = src(v)
power_texts = {k: src(v) for k, v in D["powers"].items()}
refs = collections.defaultdict(set)
for p in D["powers"]:
    pat = re.compile(r"\b%s\b" % re.escape(p))
    for key, t in texts.items():
        if pat.search(t):
            refs[p].add(own[key])
power_own = {}
for p in D["powers"]:
    r = refs[p]
    if len(r) == 1:
        power_own[p] = next(iter(r))
# powers referenced only by other powers follow them
for _ in range(4):
    for p in D["powers"]:
        if p in power_own or refs[p]:
            continue
        pat = re.compile(r"\b%s\b" % re.escape(p))
        owners = {power_own[o] for o, t in power_texts.items() if o != p and o in power_own and pat.search(t)}
        if len(owners) == 1:
            power_own[p] = next(iter(owners))
RELIC_PKGS = {"relics-combat", "relics-run", "relics-event-a", "relics-event-b"}
for p in D["powers"]:
    pkg = power_own.get(p, "powers-shared")
    own[("power", p)] = pkg

out = collections.defaultdict(lambda: collections.defaultdict(list))
for (kind, cls), pkg in sorted(own.items()):
    out[pkg][kind].append(cls)
os.makedirs(os.path.join(ROOT, "port"), exist_ok=True)
json.dump(out, open(os.path.join(ROOT, "port", "ownership.json"), "w"), indent=1, sort_keys=True)
for pkg in sorted(out):
    print(f"{pkg:22s} " + "  ".join(f"{k}:{len(v)}" for k, v in sorted(out[pkg].items())))
