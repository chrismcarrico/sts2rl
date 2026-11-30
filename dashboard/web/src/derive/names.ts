import type { Entry, Glossary } from "../schema.gen";

const CATEGORY: Record<string, keyof Glossary> = {
  card: "cards",
  relic: "relics",
  potion: "potions",
  power: "powers",
  orb: "orbs",
  monster: "monsters",
  encounter: "encounters",
  event: "events",
  act: "acts",
  character: "characters",
  enchantment: "enchantments",
  affliction: "afflictions",
};

/** `JawWorm` -> `Jaw Worm` (for ids the glossary does not know). */
export function humanize(id: string): string {
  return id.replace(/([a-z0-9])([A-Z])/g, "$1 $2").replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2");
}

export function entry(g: Glossary, kind: string, id: string): Entry | undefined {
  const cat = CATEGORY[kind];
  return cat ? (g[cat] as Record<string, Entry> | undefined)?.[id] : undefined;
}

export function name(g: Glossary, kind: string, id: string | null | undefined): string {
  if (!id) return "";
  return entry(g, kind, id)?.name ?? humanize(id);
}

const ROOMS: Record<string, string> = {
  Monster: "Monster",
  Elite: "Elite",
  Boss: "Boss",
  Event: "Event",
  Shop: "Merchant",
  RestSite: "Rest site",
  Treasure: "Treasure",
  Ancient: "Ancient",
  Unknown: "Unknown",
  ActStart: "Act start",
  Map: "Map",
  Unassigned: "—",
};

export function roomName(room: string): string {
  return ROOMS[room] ?? humanize(room);
}

/** One-letter glyph of a map point or room type. */
export function roomGlyph(room: string): string {
  return (
    { Monster: "M", Elite: "E", Boss: "B", Event: "?", Unknown: "?", Shop: "$", RestSite: "R", Treasure: "T", Ancient: "A" } as Record<string, string>
  )[room] ?? "·";
}

/** Short names of decision kinds (the engine's `SelectKind`, or `Map`). */
export const KIND_LABEL: Record<string, string> = {
  Map: "Path",
  CardReward: "Card reward",
  Rewards: "Rewards",
  RestSite: "Rest site",
  Shop: "Shop",
  Event: "Event",
  Treasure: "Treasure",
  DeckForUpgrade: "Upgrade",
  DeckForRemoval: "Remove",
  DeckForTransformation: "Transform",
  DeckForEnchantment: "Enchant",
  DeckGeneric: "Deck",
  ChooseABundle: "Bundle",
  ChooseACard: "Card",
  ChooseARelic: "Relic",
  SimpleGrid: "Cards",
  SimpleGridForRewards: "Cards",
  DiscardPotion: "Potions",
  Options: "Choice",
};

/** CSS class for a card's type (`t-attack`, `t-skill`, `t-power`, `t-other`). */
export function cardTypeClass(g: Glossary, key: string): string {
  const k = entry(g, "card", key)?.kind?.toLowerCase();
  return k === "attack" ? "t-attack" : k === "skill" ? "t-skill" : k === "power" ? "t-power" : "t-other";
}

/** CSS class for a card's rarity dot, or "" for other rarities. */
export function rarityClass(g: Glossary, key: string): string {
  const r = entry(g, "card", key)?.rarity?.toLowerCase() ?? "";
  return r.includes("uncommon") ? "uncommon" : r.includes("rare") ? "rare" : r.includes("common") ? "common" : "";
}

/** The chip class for something of `kind` with id `id`. */
export function kindClass(g: Glossary, kind: string, id: string): string {
  if (kind === "card") return cardTypeClass(g, id);
  if (kind === "relic") return "k-relic";
  if (kind === "potion") return "k-potion";
  return "";
}
