//! Class-coverage counters for fuzzing: how often each content class was actually exercised
//! (card played, monster move performed, power applied, relic obtained, potion used, orb
//! channelled, enchantment/affliction applied, encounter started, event visited).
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
