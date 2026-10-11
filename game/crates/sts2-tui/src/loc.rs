//! Embedded English localization tables (copied from the game by `tools/gen_loc.py`).

use std::collections::HashMap;
use std::sync::OnceLock;

macro_rules! tables {
    ($($name:literal),* $(,)?) => {
        const RAW: &[(&str, &str)] = &[$(($name, include_str!(concat!("../assets/loc/", $name, ".json")))),*];
    };
}

tables!(
    "cards", "relics", "powers", "potions", "monsters", "encounters", "events", "ancients", "enchantments", "afflictions", "orbs",
    "characters", "card_keywords", "intents", "static_hover_tips", "acts", "ascension", "map", "rest_site_ui", "merchant_room",
    "gameplay_ui", "card_selection", "card_reward_ui", "game_over_screen", "combat_messages",
);

type Table = HashMap<String, String>;

fn all() -> &'static HashMap<&'static str, Table> {
    static T: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    T.get_or_init(|| RAW.iter().map(|(name, raw)| (*name, serde_json::from_str::<Table>(raw).unwrap_or_else(|e| panic!("loc table {name}: {e}")))).collect())
}

/// Names of the embedded tables.
pub fn table_names() -> Vec<&'static str> {
    RAW.iter().map(|(n, _)| *n).collect()
}

/// A whole table (empty if unknown).
pub fn table(name: &str) -> &'static Table {
    static EMPTY: OnceLock<Table> = OnceLock::new();
    all().get(name).unwrap_or_else(|| EMPTY.get_or_init(Table::new))
}

/// The raw (unformatted) string for `key` in `table`.
pub fn get(table_name: &str, key: &str) -> Option<&'static str> {
    table(table_name).get(key).map(|s| s.as_str())
}

/// Raw string or `""`.
pub fn raw(table_name: &str, key: &str) -> &'static str {
    get(table_name, key).unwrap_or("")
}

/// `SOME_SLUG_NAME` -> `Some Slug Name` (the fallback for content with no table entry).
pub fn humanize(slug: &str) -> String {
    let mut out = String::with_capacity(slug.len());
    for (i, word) in slug.split(['_', '.']).filter(|w| !w.is_empty()).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut cs = word.chars();
        if let Some(c) = cs.next() {
            out.extend(c.to_uppercase());
            out.push_str(&cs.as_str().to_lowercase());
        }
    }
    out
}
