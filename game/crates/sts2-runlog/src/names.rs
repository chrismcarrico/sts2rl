//! Ids, card keys and the run's glossary of display names and descriptions (from the TUI's
//! localization tables and text formatting).

use std::collections::HashSet;
use std::fmt::Debug;
use std::sync::OnceLock;

use sts2::core::view;
use sts2::*;
use sts2_tui::{fmt, text};

use crate::schema::{Entry, Glossary};

/// An engine id as written in run documents: its variant name.
pub fn id<T: Debug>(x: T) -> String {
    format!("{x:?}")
}

/// `Bash`, `Bash+`, `SearingBlow+3`.
pub fn card_key(g: &Game, uid: CardUid) -> String {
    if uid.idx() >= g.cards.len() {
        return "?".into();
    }
    let c = g.card(uid);
    match c.upgrade {
        0 => id(c.id),
        1 => format!("{:?}+", c.id),
        n => format!("{:?}+{n}", c.id),
    }
}

fn plain(segs: &[fmt::Seg]) -> Option<String> {
    let s = fmt::plain_text(segs);
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// Whether content `kind` (`card`, `relic`, `power`, `potion`, `orb`, `enchantment`,
/// `affliction`, `monster`, `encounter`, `event`) with id `id` is not ported yet.
pub fn is_unported(kind: &str, id: &str) -> bool {
    static SET: OnceLock<HashSet<(&'static str, String)>> = OnceLock::new();
    SET.get_or_init(|| sts2::unported().into_iter().collect()).contains(&(kind, id.to_string()))
}

fn named(kind: &str, key: &str, name: String) -> Entry {
    Entry { name, unported: is_unported(kind, key), ..Default::default() }
}

impl Glossary {
    /// The card's key, adding its entry the first time the key is seen.
    pub fn card(&mut self, g: &Game, uid: CardUid) -> String {
        let key = card_key(g, uid);
        if key != "?" && !self.cards.contains_key(&key) {
            let c = g.card(uid);
            let cost = text::card_cost(g, uid);
            self.cards.insert(
                key.clone(),
                Entry {
                    name: text::card_name(g, uid),
                    text: plain(&text::card_desc(g, uid, None)),
                    kind: Some(text::card_type_name(c.ty()).to_string()),
                    rarity: Some(text::rarity_name(c.rarity()).to_string()).filter(|s| !s.is_empty()),
                    cost: (!cost.is_empty()).then_some(cost),
                    unported: is_unported("card", &id(c.id)),
                },
            );
        }
        key
    }

    pub fn relic(&mut self, g: &Game, r: RelicId) -> String {
        let key = id(r);
        if !self.relics.contains_key(&key) {
            let e = Entry { name: text::relic_name(r), text: plain(&text::relic_desc(g, r)), rarity: Some(text::relic_rarity_name(r.def().rarity).to_string()), unported: is_unported("relic", &key), ..Default::default() };
            self.relics.insert(key.clone(), e);
        }
        key
    }

    pub fn potion(&mut self, g: &Game, p: PotionId) -> String {
        let key = id(p);
        if !self.potions.contains_key(&key) {
            let e = Entry { name: text::potion_name(p), text: plain(&text::potion_desc(g, p)), rarity: Some(id(p.def().rarity)), unported: is_unported("potion", &key), ..Default::default() };
            self.potions.insert(key.clone(), e);
        }
        key
    }

    pub fn power(&mut self, g: &Game, p: PowerRef) -> String {
        let pid = g.power(p).id;
        let key = id(pid);
        if self.powers.get(&key).is_none_or(|e| e.kind.is_none()) {
            let (_, ty) = view::power_display(g, p);
            let kind = match ty {
                PowerType::Buff => "buff",
                PowerType::Debuff => "debuff",
                PowerType::None => "none",
            };
            let e = Entry { name: text::power_name(pid), text: plain(&text::power_desc_static(pid)), kind: Some(kind.into()), unported: is_unported("power", &key), ..Default::default() };
            self.powers.insert(key.clone(), e);
        }
        key
    }

    /// A power seen only in the log (it may be gone by now).
    pub fn power_id(&mut self, pid: PowerId) -> String {
        let key = id(pid);
        self.powers.entry(key.clone()).or_insert_with(|| Entry { name: text::power_name(pid), text: plain(&text::power_desc_static(pid)), unported: is_unported("power", &key), ..Default::default() });
        key
    }

    pub fn orb(&mut self, g: &Game, orb: &OrbInst) -> String {
        let key = id(orb.id);
        if !self.orbs.contains_key(&key) {
            self.orbs.insert(key.clone(), Entry { name: text::orb_name(orb.id), text: plain(&text::orb_desc(g, orb)), unported: is_unported("orb", &key), ..Default::default() });
        }
        key
    }

    pub fn orb_id(&mut self, o: OrbId) -> String {
        let key = id(o);
        self.orbs.entry(key.clone()).or_insert_with(|| named("orb", &key, text::orb_name(o)));
        key
    }

    pub fn monster(&mut self, m: MonsterId) -> String {
        let key = id(m);
        self.monsters.entry(key.clone()).or_insert_with(|| named("monster", &key, text::monster_name(m)));
        key
    }

    pub fn encounter(&mut self, e: EncounterId) -> String {
        let key = id(e);
        self.encounters.entry(key.clone()).or_insert_with(|| named("encounter", &key, text::encounter_name(e)));
        key
    }

    pub fn event(&mut self, e: EventId) -> String {
        let key = id(e);
        self.events.entry(key.clone()).or_insert_with(|| named("event", &key, text::event_title(e)));
        key
    }

    pub fn act(&mut self, a: ActId) -> String {
        let key = id(a);
        self.acts.entry(key.clone()).or_insert_with(|| named("act", &key, text::act_name(a)));
        key
    }

    pub fn character(&mut self, c: CharacterId) -> String {
        let key = id(c);
        self.characters.entry(key.clone()).or_insert_with(|| named("character", &key, text::character_name(c)));
        key
    }

    pub fn enchantment(&mut self, e: EnchantmentId) -> String {
        let key = id(e);
        self.enchantments.entry(key.clone()).or_insert_with(|| named("enchantment", &key, text::enchantment_name(e)));
        key
    }

    pub fn affliction(&mut self, a: AfflictionId) -> String {
        let key = id(a);
        self.afflictions.entry(key.clone()).or_insert_with(|| named("affliction", &key, text::affliction_name(a)));
        key
    }

    /// Everything in the glossary that is not ported, as `kind:Id` (cards by id, not key).
    pub fn unported(&self) -> Vec<String> {
        let mut out = std::collections::BTreeSet::new();
        let cats: [(&str, &std::collections::BTreeMap<String, Entry>); 9] = [
            ("card", &self.cards),
            ("relic", &self.relics),
            ("potion", &self.potions),
            ("power", &self.powers),
            ("orb", &self.orbs),
            ("monster", &self.monsters),
            ("encounter", &self.encounters),
            ("event", &self.events),
            ("enchantment", &self.enchantments),
        ];
        for (kind, m) in cats.into_iter().chain([("affliction", &self.afflictions)]) {
            for (k, e) in m {
                if e.unported {
                    out.insert(format!("{kind}:{}", k.split_once('+').map_or(k.as_str(), |x| x.0)));
                }
            }
        }
        out.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unported_lookup_matches_the_registry() {
        let all = sts2::unported();
        for (kind, name) in &all {
            assert!(is_unported(kind, name), "{kind}:{name}");
        }
        assert!(!is_unported("card", "StrikeIronclad"));
        let mut by_kind = std::collections::BTreeMap::<&str, usize>::new();
        for (k, _) in &all {
            *by_kind.entry(k).or_default() += 1;
        }
        println!("unported: {by_kind:?}");
    }
}
