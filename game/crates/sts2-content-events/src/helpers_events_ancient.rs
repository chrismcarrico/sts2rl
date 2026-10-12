//! Helpers shared by the `events-ancient` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// An ancient's `RelicOption<T>()` list for `event` (page `INITIAL`).
pub fn relic_options(event: EventId, relics: &[RelicId]) -> Vec<EventOption> {
    relics.iter().map(|r| event::relic_option(event, *r, "INITIAL")).collect()
}

/// `Owner.Deck.Cards.Count(ModelDb.Enchantment<T>().CanEnchant)`
pub fn count_enchantable(g: &Game, id: EnchantmentId) -> usize {
    g.player.deck.iter().filter(|c| CardCmd::can_enchant(g, id, **c)).count()
}

/// `RelicModel.AddsPet` (true for `Byrdpip` and `PaelsLegion` only).
fn adds_pet(r: RelicId) -> bool {
    matches!(r, RelicId::Byrdpip | RelicId::PaelsLegion)
}

/// `Player.HasEventPet()`, ported literally: a relic with `AddsPet`, otherwise a `ByrdonisEgg` in
/// the deck. (`run::has_event_pet` in the engine omits the egg; see the package notes.)
pub fn has_event_pet(g: &Game) -> bool {
    if !g.player.relics.iter().any(|r| adds_pet(r.id)) {
        return g.player.deck.iter().any(|c| g.card(*c).id == CardId::ByrdonisEgg);
    }
    true
}

/// `UnlockState.Characters` with every epoch revealed: `ModelDb.AllCharacters`, in its order.
pub const UNLOCKED_CHARACTERS: [CharacterId; 5] =
    [CharacterId::Ironclad, CharacterId::Silent, CharacterId::Regent, CharacterId::Necrobinder, CharacterId::Defect];

/// `ArchaicTooth.TranscendenceUpgrades` (repeated from the relics crate's
/// `helpers_relics_event_a::TRANSCENDENCE_UPGRADES`, which this crate cannot import).
pub const TRANSCENDENCE_UPGRADES: [(CardId, CardId); 5] = [
    (CardId::Bash, CardId::Break),
    (CardId::Neutralize, CardId::Suppress),
    (CardId::Unleash, CardId::Protector),
    (CardId::FallingStar, CardId::MeteorShower),
    (CardId::Dualcast, CardId::Quadcast),
];

/// `dusty_tome::ANCIENT_CARD` (relics crate): `CardId as i32 + 1`, 0 = null.
pub const DUSTY_TOME_ANCIENT_CARD: usize = 0;
/// `sea_glass::CHARACTER_ID` (relics crate): `CharacterId as i32 + 1`, 0 = null.
pub const SEA_GLASS_CHARACTER_ID: usize = 0;
/// `touch_of_orobas::STARTER_RELIC` (relics crate): `RelicId as i32 + 1`, 0 = null.
pub const TOUCH_OF_OROBAS_STARTER_RELIC: usize = 0;
/// `touch_of_orobas::UPGRADED_RELIC` (relics crate): `RelicId as i32 + 1`, 0 = null.
pub const TOUCH_OF_OROBAS_UPGRADED_RELIC: usize = 1;

/// `DustyTome.SetupForPlayer(player)`: one `PlayerRng.Rewards.NextItem` over the character's unlocked
/// Ancient-rarity cards that are not transcendence cards. Returns the relic's slots.
pub fn dusty_tome_setup_for_player(cx: &mut Cx) -> [i32; 6] {
    let items: Vec<CardId> = CardFactory::character_cards(cx.g)
        .into_iter()
        .filter(|c| c.def().rarity == CardRarity::Ancient && !TRANSCENDENCE_UPGRADES.iter().any(|(_, a)| a == c))
        .collect();
    // `NextItem(items).Id` throws on an empty list in C#.
    let card = cx.player_rng(PStream::Rewards).next_item(&items).expect("an ancient card");
    let mut state = [0; 6];
    state[DUSTY_TOME_ANCIENT_CARD] = card as i32 + 1;
    state
}

/// `seaGlass.CharacterId = character.Id`: the relic's slots.
pub fn sea_glass_for(character: CharacterId) -> [i32; 6] {
    let mut state = [0; 6];
    state[SEA_GLASS_CHARACTER_ID] = character as i32 + 1;
    state
}

/// `TouchOfOrobas.GetUpgradedStarterRelic(starterRelic)` (`RefinementUpgrades`, Circlet otherwise).
fn upgraded_starter_relic(starter_relic: RelicId) -> RelicId {
    match starter_relic {
        RelicId::BurningBlood => RelicId::BlackBlood,
        RelicId::RingOfTheSnake => RelicId::RingOfTheDrake,
        RelicId::DivineRight => RelicId::DivineDestiny,
        RelicId::BoundPhylactery => RelicId::PhylacteryUnbound,
        RelicId::CrackedCore => RelicId::InfusedCore,
        _ => RelicId::Circlet,
    }
}

/// `TouchOfOrobas.SetupForPlayer(player)`: `Some(slots)` where the C# returns true (the player has
/// a Starter-rarity relic; the first one is used).
pub fn touch_of_orobas_setup_for_player(g: &Game) -> Option<[i32; 6]> {
    let starter = g.player.relics.iter().find(|r| r.id.def().rarity == RelicRarity::Starter)?.id;
    let mut state = [0; 6];
    state[TOUCH_OF_OROBAS_STARTER_RELIC] = starter as i32 + 1;
    state[TOUCH_OF_OROBAS_UPGRADED_RELIC] = upgraded_starter_relic(starter) as i32 + 1;
    Some(state)
}

/// `ArchaicTooth.SetupForPlayer(player)`: true when the deck has a transcendence starter card.
/// The C# also builds the transformed card to fill `StarterCard` / `AncientCard`, which only feed
/// the relic's description (the relic's port keeps no slots and recomputes both when obtained).
pub fn archaic_tooth_setup_for_player(g: &Game) -> bool {
    g.player.deck.iter().any(|c| TRANSCENDENCE_UPGRADES.iter().any(|(s, _)| *s == g.card(*c).id))
}
