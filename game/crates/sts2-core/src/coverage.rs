//! Class-coverage counters for fuzzing: how often each content class was actually exercised
//! (card played, monster move performed, power applied, relic obtained, potion used, orb
//! channelled, enchantment/affliction applied, encounter started, event visited).
//!
//! Two kinds of class can never reach their main counter, so they have a second definition:
//! - a card that cannot be played by definition (`Unplayable` keyword, or no energy cost at all:
//!   curses, statuses, quest cards, the Knowledge Demon's choices) counts when it is drawn in
//!   combat, when one of its own hooks runs, or when it is picked on a choose-a-card screen
//!   ([`passive_card`]). A playable card still counts only when it is played.
//! - a pet (`Osty`, `Byrdpip`, `PaelsLegion`) never performs a move; it counts when it is added to
//!   a combat as a pet (`PlayerCmd.AddPet`).
//!
//! An encounter also counts when a combat-layout event generates it on entering the room
//! (`EventModel.GenerateInternalCombatState`), whether or not the event goes on to fight it.
//!
//! Compiled to nothing unless the `coverage` feature is on.

/// The kinds of class that are counted, in report order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kind {
    Card,
    Power,
    Relic,
    Potion,
    Orb,
    Enchantment,
    Affliction,
    Monster,
    Encounter,
    Event,
}

pub const KINDS: [Kind; 10] =
    [Kind::Card, Kind::Power, Kind::Relic, Kind::Potion, Kind::Orb, Kind::Enchantment, Kind::Affliction, Kind::Monster, Kind::Encounter, Kind::Event];

#[cfg(feature = "coverage")]
mod imp {
    use super::Kind;
    use std::sync::atomic::{AtomicU32, Ordering};

    const SLOTS: usize = 1024;
    static COUNTS: [[AtomicU32; SLOTS]; 10] = [const { [const { AtomicU32::new(0) }; SLOTS] }; 10];

    #[inline]
    pub fn hit(kind: Kind, id: usize) {
        COUNTS[kind as usize][id].fetch_add(1, Ordering::Relaxed);
    }
    pub fn count(kind: Kind, id: usize) -> u32 {
        COUNTS[kind as usize][id].load(Ordering::Relaxed)
    }
}

/// Records one use of class `id` of `kind`.
#[inline(always)]
pub fn hit(kind: Kind, id: usize) {
    #[cfg(feature = "coverage")]
    imp::hit(kind, id);
    #[cfg(not(feature = "coverage"))]
    let _ = (kind, id);
}

/// Records that card class `id` was drawn, had a hook run, or was picked on a choose-a-card
/// screen. Counts only for cards that cannot be played by definition; see the module docs.
#[inline(always)]
pub fn passive_card(id: crate::gen::CardId) {
    #[cfg(feature = "coverage")]
    {
        let d = id.def();
        if d.keywords.contains(crate::types::Keywords::UNPLAYABLE) || (d.cost < 0 && !d.cost_x) {
            imp::hit(Kind::Card, id as usize);
        }
    }
    #[cfg(not(feature = "coverage"))]
    let _ = id;
}

/// How often class `id` of `kind` was used (always 0 without the `coverage` feature).
pub fn count(kind: Kind, id: usize) -> u32 {
    #[cfg(feature = "coverage")]
    return imp::count(kind, id);
    #[cfg(not(feature = "coverage"))]
    {
        let _ = (kind, id);
        0
    }
}

pub fn enabled() -> bool {
    cfg!(feature = "coverage")
}

impl Kind {
    /// The lower-case label used in reports and in the recorded fuzz baseline.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Card => "card",
            Kind::Power => "power",
            Kind::Relic => "relic",
            Kind::Potion => "potion",
            Kind::Orb => "orb",
            Kind::Enchantment => "enchantment",
            Kind::Affliction => "affliction",
            Kind::Monster => "monster",
            Kind::Encounter => "encounter",
            Kind::Event => "event",
        }
    }
}

/// Every counted class: (kind, C# class name, index into the kind's counters), in report order.
pub fn all_classes() -> Vec<(Kind, &'static str, usize)> {
    use crate::gen::*;
    let mut out = Vec::new();
    macro_rules! add {
        ($kind:expr, $id:ident) => {
            out.extend($id::ALL.iter().map(|x| ($kind, x.name(), *x as usize)));
        };
    }
    add!(Kind::Card, CardId);
    add!(Kind::Power, PowerId);
    add!(Kind::Relic, RelicId);
    add!(Kind::Potion, PotionId);
    add!(Kind::Orb, OrbId);
    add!(Kind::Enchantment, EnchantmentId);
    add!(Kind::Affliction, AfflictionId);
    add!(Kind::Monster, MonsterId);
    add!(Kind::Encounter, EncounterId);
    add!(Kind::Event, EventId);
    out
}

/// The classes exercised so far in this process, one `"<kind> <Class>"` line each, in report
/// order: the format of the recorded fuzz baseline (`crates/sts2/tests/data/coverage_fuzz_baseline.txt`).
pub fn exercised_lines() -> Vec<String> {
    all_classes().into_iter().filter(|(k, _, i)| count(*k, *i) > 0).map(|(k, n, _)| format!("{} {n}", k.label())).collect()
}
