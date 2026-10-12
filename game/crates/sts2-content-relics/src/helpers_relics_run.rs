//! Helpers shared by the `relics-run` package's classes in this crate (owned by that package).

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// Extra registrations (custom stun moves, ...).
pub fn register(_r: &mut Registry) {}

/// `RelicModel.IsBeforeAct3TreasureChest(runState)`: `TotalFloor < 41` in single player
/// (38 with more than one player).
pub fn is_before_act3_treasure_chest(g: &Game) -> bool {
    run::is_before_act3_treasure_chest(g)
}

/// `RoomType.IsCombatRoom()`
pub fn is_combat_room(room_type: RoomType) -> bool {
    matches!(room_type, RoomType::Monster | RoomType::Elite | RoomType::Boss)
}

/// `Owner.RunState.CurrentRoom is CombatRoom`: a combat exists from room entry until the room is left
/// (the reward screen included).
pub fn current_room_is_combat(g: &Game) -> bool {
    g.combat.is_some()
}

/// `cardCreationResult.ModifyCard(RunState.CloneCard(card) + CardCmd.Upgrade)`: replaces `cards[i]`
/// by an upgraded clone.
pub fn replace_with_upgraded_clone(g: &mut Game, cards: &mut [CardUid], i: usize) {
    let card2 = run::clone_card(g, cards[i]);
    CardCmd::upgrade(g, card2);
    cards[i] = card2;
}

/// `EggRelicHelper.UpgradeValidCards(cards, cardType, eggRelic)`
pub fn upgrade_valid_cards(g: &mut Game, cards: &mut [CardUid], card_type: CardType) {
    for i in 0..cards.len() {
        let card = cards[i];
        if g.card(card).ty() == card_type && g.card(card).is_upgradable() {
            replace_with_upgraded_clone(g, cards, i);
        }
    }
}

/// `TryModifyCardBeingAddedToDeck` of the egg relics; `skip_upgraded` is Molten Egg's extra
/// `CurrentUpgradeLevel >= 1` guard.
pub fn egg_modify_card_being_added(g: &mut Game, card: CardUid, card_type: CardType, skip_upgraded: bool, replacement: &mut Option<CardUid>) {
    if g.card(card).ty() != card_type {
        return;
    }
    if !g.card(card).is_upgradable() {
        return;
    }
    if skip_upgraded && g.card(card).upgrade >= 1 {
        return;
    }
    let new_card = run::clone_card(g, card);
    CardCmd::upgrade(g, new_card);
    *replacement = Some(new_card);
}

/// The shared `AfterRoomEntered` of the "start each combat with N of a power" relics.
pub fn apply_power_on_combat_room(cx: &mut Cx, room: &RoomInfo, relic: RelicId, power: PowerId, var: Var) -> R {
    if room.is_combat {
        let amount = cx.relic_var(relic, var);
        PowerCmd::apply(cx, power, cx.player_creature(), amount, Some(cx.player_creature()), None)?;
    }
    Ok(())
}
