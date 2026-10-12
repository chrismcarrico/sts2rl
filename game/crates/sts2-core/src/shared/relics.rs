//! Relic members that other content classes (events, the view layer) reach into: static tables,
//! `SetupForPlayer` methods and the layout of the `state` slots that carry `[SavedProperty]` fields.

use crate::gen::*;
use crate::registry::relic_b;
use crate::state::*;
use crate::types::*;

/// `ArchaicTooth.TranscendenceUpgrades` (starter card -> ancient card), in dictionary order.
pub const TRANSCENDENCE_UPGRADES: [(CardId, CardId); 5] = [
    (CardId::Bash, CardId::Break),
    (CardId::Neutralize, CardId::Suppress),
    (CardId::Unleash, CardId::Protector),
    (CardId::FallingStar, CardId::MeteorShower),
    (CardId::Dualcast, CardId::Quadcast),
];

/// `RelicModel.SpawnsPets` (true for `Byrdpip`, `BoundPhylactery` and `PhylacteryUnbound` only).
fn spawns_pets(r: RelicId) -> bool {
    matches!(r, RelicId::Byrdpip | RelicId::BoundPhylactery | RelicId::PhylacteryUnbound)
}

/// `RelicModel.IsTradable`
pub fn is_tradable(g: &Game, r: &RelicInst) -> bool {
    if relic_b(r.id).is_used_up(g, r.uid) {
        return false;
    }
    // HasUponPickupEffect
    if r.id.def().upon_pickup {
        return false;
    }
    if r.is_melted {
        return false;
    }
    if spawns_pets(r.id) {
        return false;
    }
    !matches!(r.id.def().rarity, RelicRarity::Starter | RelicRarity::Event | RelicRarity::Ancient)
}

/// `ArchaicTooth`
pub mod archaic_tooth {
    use super::*;

    /// `GetTranscendenceStarterCard(player)`: the first deck card that has a transcendence upgrade.
    pub fn transcendence_starter_card(g: &Game) -> Option<CardUid> {
        g.player.deck.iter().copied().find(|c| TRANSCENDENCE_UPGRADES.iter().any(|(s, _)| *s == g.card(*c).id))
    }
}

/// `DustyTome`
pub mod dusty_tome {
    use super::*;

    /// `AncientCard` (`[SavedProperty] ModelId?`): `CardId as i32 + 1`, 0 = null.
    pub const ANCIENT_CARD: usize = 0;

    /// `SetupForPlayer(player)`: one `PlayerRng.Rewards.NextItem` over the character's unlocked
    /// Ancient-rarity cards that are not transcendence cards.
    pub fn setup_for_player(g: &mut Game) -> CardId {
        let items: Vec<CardId> = crate::factory::character_cards(g)
            .into_iter()
            .filter(|c| c.def().rarity == CardRarity::Ancient && !TRANSCENDENCE_UPGRADES.iter().any(|(_, a)| a == c))
            .collect();
        // `NextItem(items).Id` throws on an empty list in C#.
        g.player_rng(PStream::Rewards).next_item(&items).expect("an ancient card")
    }

    /// The relic's slots once `AncientCard` is `card`.
    pub fn state_for(card: CardId) -> [i32; 6] {
        let mut state = [0; 6];
        state[ANCIENT_CARD] = card as i32 + 1;
        state
    }
}

/// `SeaGlass`
pub mod sea_glass {
    use super::*;

    /// `CharacterId` (`[SavedProperty]`): `CharacterId as i32 + 1`, 0 = null. Whoever creates the
    /// relic (Orobas) sets it before the relic is obtained.
    pub const CHARACTER_ID: usize = 0;

    /// `seaGlass.CharacterId = character.Id`: the relic's slots.
    pub fn state_for(character: CharacterId) -> [i32; 6] {
        let mut state = [0; 6];
        state[CHARACTER_ID] = character as i32 + 1;
        state
    }
}

/// `TouchOfOrobas`
pub mod touch_of_orobas {
    use super::*;

    /// `StarterRelic` (`[SavedProperty]`): `RelicId as i32 + 1`, 0 = null (set by `SetupForPlayer`).
    pub const STARTER_RELIC: usize = 0;
    /// `UpgradedRelic` (`[SavedProperty]`): `RelicId as i32 + 1`, 0 = null.
    pub const UPGRADED_RELIC: usize = 1;

    /// `GetUpgradedStarterRelic(starterRelic)` (`RefinementUpgrades`, Circlet otherwise).
    pub fn upgraded_starter_relic(starter_relic: RelicId) -> RelicId {
        match starter_relic {
            RelicId::BurningBlood => RelicId::BlackBlood,
            RelicId::RingOfTheSnake => RelicId::RingOfTheDrake,
            RelicId::DivineRight => RelicId::DivineDestiny,
            RelicId::BoundPhylactery => RelicId::PhylacteryUnbound,
            RelicId::CrackedCore => RelicId::InfusedCore,
            _ => RelicId::Circlet,
        }
    }

    /// `SetupForPlayer(player)`: `Some(slots)` where the C# returns true (the player has a
    /// Starter-rarity relic; the first one is used).
    pub fn setup_for_player(g: &Game) -> Option<[i32; 6]> {
        let starter = g.player.relics.iter().find(|r| r.id.def().rarity == RelicRarity::Starter)?.id;
        let mut state = [0; 6];
        state[STARTER_RELIC] = starter as i32 + 1;
        state[UPGRADED_RELIC] = upgraded_starter_relic(starter) as i32 + 1;
        Some(state)
    }
}

/// `PaelsTooth`
pub mod paels_tooth {
    use super::*;

    /// `SerializableCards` (`[SavedProperty]`, at most `cardsCount` = 5 entries): slots 0.. hold, in
    /// list order, `uid + 1` of a pile-less run copy of each removed card (0 = no entry).
    pub const MAX_CARDS: usize = 6;

    /// The stored cards, in list order.
    pub fn stored(state: &[i32; 6]) -> Vec<CardUid> {
        state.iter().take_while(|v| **v != 0).map(|v| CardUid((*v - 1) as u32)).collect()
    }
}
