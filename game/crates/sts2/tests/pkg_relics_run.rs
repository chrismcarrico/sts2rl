//! Package `relics-run`: shared relics that touch the run layer (pickup effects, rewards, shop,
//! rest site, map, gold, potions, treasure). Expected numbers are taken from the C# embedded in
//! each ported file.
mod common;
use common::*;
use sts2::core::exec::ChoiceItem;
use sts2::core::map::MapPointType;
#[allow(unused_imports)]
use sts2::core::prelude::{
    card, combat, dec, hook, relic_b, rest, rewards, shop, CardCmd, CardCreationFlags, CardCreationOptions, CardCreationSource, CardFilter,
    CardPileCmd, CardRarityOddsType, CreatureCmd, Dec, PlayerCmd, PotionCmd, PowerCmd, RelicCmd, RestOption, ShopEntryInfo,
};
use sts2::core::run;
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

/// A new Ironclad run advanced past Neow to the map.
fn new_run(seed: &str) -> Sim {
    sts2::init();
    let mut sim = Sim::new_run(seed, CharacterId::Ironclad, 0);
    while sim.context() != Context::Map {
        let a = sim.legal_actions()[0];
        sim.step(a);
    }
    sim
}

fn give(sim: &mut Sim, id: RelicId) {
    sim.with_cx(|cx| RelicCmd::obtain(cx, PlayerId::P0, id).map(|_| ()));
}

fn relic_state(sim: &Sim, id: RelicId) -> [i32; 6] {
    sim.g.players[0].relics.iter().find(|r| r.id == id).expect("relic").state
}

fn set_relic_state(sim: &mut Sim, id: RelicId, slot: usize, v: i32) {
    sim.g.players[0].relics.iter_mut().find(|r| r.id == id).expect("relic").state[slot] = v;
}

/// Turns every reachable map point into `ty` and travels to the first one.
fn go(sim: &mut Sim, ty: MapPointType) {
    assert_eq!(sim.context(), Context::Map);
    let coords = run::travelable_coords(&sim.g);
    let m = sim.g.run_mut().map.as_mut().expect("map");
    for c in &coords {
        let p = m.get_point(c.col, c.row).expect("point");
        m.points[p as usize].ty = ty;
    }
    let c = coords[0];
    sim.step(Action::Travel { col: c.col as i8, row: c.row as i8 });
}

fn items(sim: &Sim) -> Vec<ChoiceItem> {
    sim.pending_choice().expect("a pending choice").0.items.clone()
}

fn select_where(sim: &mut Sim, f: impl Fn(&ChoiceItem) -> bool) {
    let idx = items(sim).iter().position(f).expect("no such choice item") as u16;
    sim.step(Action::Select { idx });
}

fn rest_options(sim: &Sim) -> Vec<RestOption> {
    items(sim)
        .iter()
        .filter_map(|i| match i {
            ChoiceItem::RestOption(o) => Some(*o),
            _ => None,
        })
        .collect()
}

fn select_rest(sim: &mut Sim, o: RestOption) {
    select_where(sim, |i| *i == ChoiceItem::RestOption(o));
}

/// Makes the next treasure chest hold `relic`, opens it and takes the relic.
fn obtain_from_treasure(sim: &mut Sim, relic: RelicId) {
    sim.g.run_mut().shared_bag.deques =
        vec![(RelicRarity::Common, vec![relic]), (RelicRarity::Uncommon, vec![relic]), (RelicRarity::Rare, vec![relic])];
    go(sim, MapPointType::Treasure);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Treasure));
    assert_eq!(items(sim), vec![ChoiceItem::Relic(relic)]);
    sim.step(Action::Select { idx: 0 });
    assert!(sim.g.has_relic_of(PlayerId::P0, relic));
}

/// Wins the current combat: everything but one enemy is killed outright, the last one is left
/// at 1 HP and hit with an attack card so the victory comes from a real root action.
fn win_combat(sim: &mut Sim) {
    for _ in 0..60 {
        if sim.context() != Context::CombatPlay {
            return;
        }
        let alive: Vec<CreatureId> = sim.g.combat().enemies.iter().copied().filter(|e| sim.g.creature(*e).is_alive()).collect();
        if alive.len() > 1 {
            sim.with_cx(|cx| CreatureCmd::kill_all(cx, &alive[1..], true));
        }
        for e in &alive[..1] {
            let c = sim.g.creature_mut(*e);
            c.hp = 1;
            c.block = 0;
        }
        let acts = sim.legal_actions().to_vec();
        let attack = acts.iter().copied().find(|a| match a {
            Action::PlayCard { hand, target: Some(_) } => sim.g.card(sim.g.combat().pcs[0].hand[*hand as usize]).ty() == CardType::Attack,
            _ => false,
        });
        sim.step(attack.unwrap_or(Action::EndTurn));
    }
    panic!("combat did not end: {:?}", sim.context());
}

/// Travels to a room of type `ty`, wins the combat there and stops at the rewards screen.
fn win_room(sim: &mut Sim, ty: MapPointType) {
    go(sim, ty);
    assert_eq!(sim.context(), Context::CombatPlay);
    win_combat(sim);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
}

fn packs(sim: &Sim) -> Vec<Vec<CardUid>> {
    items(sim)
        .into_iter()
        .filter_map(|i| match i {
            ChoiceItem::CardPack(c) => Some(c),
            _ => None,
        })
        .collect()
}

fn golds(sim: &Sim) -> Vec<i32> {
    items(sim)
        .into_iter()
        .filter_map(|i| match i {
            ChoiceItem::Gold(n) => Some(n),
            _ => None,
        })
        .collect()
}

fn shop_entries(sim: &Sim) -> Vec<(ShopEntryInfo, i32)> {
    items(sim)
        .into_iter()
        .filter_map(|i| match i {
            ChoiceItem::ShopEntry { entry, cost, .. } => Some((entry, cost)),
            _ => None,
        })
        .collect()
}

/// Unmodified prices of the open shop, in display order.
fn shop_base_costs(sim: &Sim) -> Vec<i32> {
    let s = sim.g.run().shops[0].as_ref().expect("shop");
    let mut out: Vec<i32> = Vec::new();
    out.extend(s.character_cards.iter().chain(s.colorless_cards.iter()).filter(|e| e.card.is_some()).map(|e| e.cost));
    out.extend(s.relics.iter().filter(|e| e.0.is_some()).map(|e| e.1));
    out.extend(s.potions.iter().filter(|e| e.0.is_some()).map(|e| e.1));
    out.push(shop::removal_cost(&sim.g, PlayerId::P0));
    out
}

fn deck_count(sim: &Sim, f: impl Fn(&CardInst) -> bool) -> usize {
    sim.g.players[0].deck.iter().filter(|c| f(sim.g.card(**c))).count()
}

fn combat_cards(sim: &Sim) -> Vec<CardUid> {
    let c = sim.g.combat();
    ALL_PILES.iter().flat_map(|p| c.pcs[0].pile(*p).iter().copied()).collect()
}

fn sandbox(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], potions: &[PotionId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new(seed, CharacterId::Ironclad);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(relics.to_vec());
    spec.potions = potions.to_vec();
    Sim::sandbox(&spec)
}

fn use_first_potion(sim: &mut Sim) {
    let a = sim.legal_actions().iter().copied().find(|a| matches!(a, Action::UsePotion { .. })).expect("a usable potion");
    sim.step(a);
}

const FIVE_DEF: [(CardId, u8); 5] = [(DEF, 0); 5];

// ------------------------------------------------------------------ start-of-combat powers

fn combat_start_power(relic: RelicId, power: PowerId) -> i32 {
    let mut sim = game("RR-START", CharacterId::Ironclad, &FIVE_DEF, &[relic]);
    fight(&mut sim, &[DUMMY]);
    power_of(&sim, power)
}

fn power_of(sim: &Sim, id: PowerId) -> i32 {
    power(sim, P, id)
}

#[test]
fn vajra_gives_one_strength_each_combat() {
    assert_eq!(combat_start_power(RelicId::Vajra, PowerId::StrengthPower), 1);
}

#[test]
fn oddly_smooth_stone_gives_one_dexterity_each_combat() {
    assert_eq!(combat_start_power(RelicId::OddlySmoothStone, PowerId::DexterityPower), 1);
}

#[test]
fn bronze_scales_gives_three_thorns_each_combat() {
    assert_eq!(combat_start_power(RelicId::BronzeScales, PowerId::ThornsPower), 3);
}

#[test]
fn gorget_gives_four_plating_each_combat() {
    assert_eq!(combat_start_power(RelicId::Gorget, PowerId::PlatingPower), 4);
}

#[test]
fn sling_of_courage_gives_two_strength_in_elite_rooms_only() {
    assert_eq!(combat_start_power(RelicId::SlingOfCourage, PowerId::StrengthPower), 0);
    let mut sim = new_run("RR-SLING");
    give(&mut sim, RelicId::SlingOfCourage);
    go(&mut sim, MapPointType::Elite);
    assert_eq!(sim.context(), Context::CombatPlay);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 2);
}

#[test]
fn girya_gives_strength_per_lift_and_offers_lift_up_to_three_times() {
    let mut sim = game("RR-GIRYA", CharacterId::Ironclad, &FIVE_DEF, &[RelicId::Girya]);
    set_relic_state(&mut sim, RelicId::Girya, 0, 2);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 2);
    assert_eq!(relic_b(RelicId::Girya).display_amount(&sim.g, sim.g.get_relic_of(PlayerId::P0, RelicId::Girya).unwrap()), Some(2));

    let mut sim = game("RR-GIRYA0", CharacterId::Ironclad, &FIVE_DEF, &[RelicId::Girya]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 0);

    let mut sim = new_run("RR-GIRYA2");
    give(&mut sim, RelicId::Girya);
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(sim.context(), Context::Choice(SelectKind::RestSite));
    assert_eq!(rest_options(&sim), vec![RestOption::Heal, RestOption::Smith { count: 1 }, RestOption::Lift]);
    select_rest(&mut sim, RestOption::Lift);
    assert_eq!(relic_state(&sim, RelicId::Girya)[0], 1);
    assert_eq!(sim.context(), Context::Map);
    // maxLifts = 3
    set_relic_state(&mut sim, RelicId::Girya, 0, 3);
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(rest_options(&sim), vec![RestOption::Heal, RestOption::Smith { count: 1 }]);
}

// ------------------------------------------------------------------ combat relics

#[test]
fn belt_buckle_gives_two_dexterity_while_no_potions_are_held() {
    let mut sim = sandbox("RR-BELT", &FIVE_DEF, &[RelicId::BeltBuckle], &[]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 2);
    // Procuring a potion removes it, using the potion restores it.
    sim.with_cx(|cx| PotionCmd::try_to_procure(cx, PlayerId::P0, PotionId::BlockPotion).map(|_| ()));
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 0);
    use_first_potion(&mut sim);
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 2);
    // Obtained mid-combat with no potions.
    let mut sim = sandbox("RR-BELT3", &FIVE_DEF, &[], &[]);
    fight(&mut sim, &[DUMMY]);
    give(&mut sim, RelicId::BeltBuckle);
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 2);
}

#[test]
fn belt_buckle_with_a_potion_gives_nothing_until_it_is_discarded() {
    let mut sim = sandbox("RR-BELT2", &FIVE_DEF, &[RelicId::BeltBuckle], &[PotionId::BlockPotion]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 0);
    sim.step(Action::DiscardPotion { slot: 0 });
    assert_eq!(power_of(&sim, PowerId::DexterityPower), 2);
}

#[test]
fn burning_sticks_copies_the_first_exhausted_skill_each_combat() {
    let mut sim = game("RR-STICKS", CharacterId::Ironclad, &[(STRIKE, 0), (DEF, 1), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::BurningSticks]);
    fight(&mut sim, &[DUMMY]);
    // An attack does not trigger it.
    let strike = sim.g.combat().pcs[0].hand[hand_index(&sim, STRIKE) as usize];
    sim.with_cx(|cx| CardCmd::exhaust(cx, strike, false));
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 4);
    assert_eq!(relic_state(&sim, RelicId::BurningSticks)[0], 0);
    // The first Skill does: an identical copy (upgrade included) goes to the hand.
    let upgraded = *sim.g.combat().pcs[0].hand.iter().find(|c| sim.g.card(**c).is_upgraded()).unwrap();
    sim.with_cx(|cx| CardCmd::exhaust(cx, upgraded, false));
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 4);
    assert_eq!(sim.g.combat().pcs[0].hand.iter().filter(|c| sim.g.card(**c).is_upgraded()).count(), 1);
    assert_eq!(relic_state(&sim, RelicId::BurningSticks)[0], 1);
    // Only once per combat.
    let next = sim.g.combat().pcs[0].hand[0];
    sim.with_cx(|cx| CardCmd::exhaust(cx, next, false));
    assert_eq!(sim.g.combat().pcs[0].hand.len(), 3);
}

#[test]
fn ghost_seed_makes_basic_strikes_and_defends_ethereal() {
    let mut sim = game("RR-GHOST", CharacterId::Ironclad, &[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (CardId::Bash, 0)], &[RelicId::GhostSeed]);
    fight(&mut sim, &[DUMMY]);
    for c in combat_cards(&sim) {
        let expect = sim.g.card(c).id != CardId::Bash;
        assert_eq!(card::has_keyword(&sim.g, c, Keywords::ETHEREAL), expect, "{:?}", sim.g.card(c).id);
    }
    // Deck copies are untouched.
    assert!(sim.g.players[0].deck.iter().all(|c| !sim.g.card(*c).keywords.contains(Keywords::ETHEREAL)));
    // A card entering combat later is affected too.
    sim.with_cx(|cx| CardPileCmd::add_to_combat_and_preview(cx, PlayerId::P0, STRIKE, PileType::Hand, 1, true, CardPilePosition::Bottom).map(|_| ()));
    let last = *sim.g.combat().pcs[0].hand.last().unwrap();
    assert!(card::has_keyword(&sim.g, last, Keywords::ETHEREAL));
}

#[test]
fn permafrost_gives_seven_unpowered_block_on_the_first_power_played() {
    let deck = [(CardId::Inflame, 0), (CardId::Inflame, 0), (DEF, 0), (DEF, 0), (DEF, 0)];
    let mut sim = game("RR-PERMA", CharacterId::Ironclad, &deck, &[RelicId::Permafrost]);
    fight(&mut sim, &[DUMMY]);
    // Unpowered: Dexterity and Frail do not change it.
    apply_power(&mut sim, P, PowerId::DexterityPower, 3);
    apply_power(&mut sim, P, PowerId::FrailPower, 2);
    play(&mut sim, CardId::Inflame, None);
    assert_eq!(block(&sim, P), 7);
    play(&mut sim, CardId::Inflame, None);
    assert_eq!(block(&sim, P), 7);
    // A non-power card never triggers it.
    let mut sim = game("RR-PERMA2", CharacterId::Ironclad, &[(STRIKE, 0); 5], &[RelicId::Permafrost]);
    fight(&mut sim, &[DUMMY]);
    let e = enemy(&sim, 0);
    play(&mut sim, STRIKE, Some(e));
    assert_eq!(block(&sim, P), 0);
}

#[test]
fn reptile_trinket_gives_three_temporary_strength_per_potion_used() {
    let mut sim = sandbox("RR-REPTILE", &FIVE_DEF, &[RelicId::ReptileTrinket], &[PotionId::BlockPotion, PotionId::BlockPotion]);
    fight(&mut sim, &[DUMMY]);
    use_first_potion(&mut sim);
    assert_eq!(power_of(&sim, PowerId::ReptileTrinketPower), 3);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 3);
    use_first_potion(&mut sim);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 6);
    end_turns(&mut sim, 1);
    assert_eq!(power_of(&sim, PowerId::StrengthPower), 0);
}

#[test]
fn stone_calendar_deals_52_to_all_enemies_at_the_end_of_turn_seven() {
    let mut sim = game("RR-CAL", CharacterId::Ironclad, &FIVE_DEF, &[RelicId::StoneCalendar]);
    fight(&mut sim, &[DUMMY, DUMMY]);
    let me = sim.g.get_relic_of(PlayerId::P0, RelicId::StoneCalendar).unwrap();
    assert_eq!(relic_b(RelicId::StoneCalendar).display_amount(&sim.g, me), Some(1));
    // Unpowered: neither Strength nor Vulnerable changes the 52.
    apply_power(&mut sim, P, PowerId::StrengthPower, 5);
    let (a, b) = (enemy(&sim, 0), enemy(&sim, 1));
    apply_power(&mut sim, a, PowerId::VulnerablePower, 99);
    end_turns(&mut sim, 6);
    assert_eq!((hp(&sim, a), hp(&sim, b)), (9999, 9999));
    assert_eq!(sim.g.combat().turn_number, 7);
    end_turns(&mut sim, 1);
    assert_eq!((hp(&sim, a), hp(&sim, b)), (9947, 9947));
    assert_eq!(relic_b(RelicId::StoneCalendar).display_amount(&sim.g, me), None);
    end_turns(&mut sim, 1);
    assert_eq!((hp(&sim, a), hp(&sim, b)), (9947, 9947));
}

#[test]
fn stone_cracker_upgrades_two_draw_pile_cards_at_combat_start() {
    let deck: Vec<(CardId, u8)> = (0..10).map(|i| (if i < 5 { STRIKE } else { DEF }, 0)).collect();
    let mut sim = game("RR-CRACK", CharacterId::Ironclad, &deck, &[RelicId::StoneCracker]);
    fight(&mut sim, &[DUMMY]);
    let upgraded = combat_cards(&sim).into_iter().filter(|c| sim.g.card(*c).is_upgraded()).count();
    assert_eq!(upgraded, 2);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded()), 0);
    // Same seed, same picks.
    let mut again = game("RR-CRACK", CharacterId::Ironclad, &deck, &[RelicId::StoneCracker]);
    fight(&mut again, &[DUMMY]);
    assert_eq!(sim.state_hash(), again.state_hash());
    // Fewer upgradable cards than the count: all of them.
    let mut sim = game("RR-CRACK2", CharacterId::Ironclad, &[(STRIKE, 1), (STRIKE, 1), (STRIKE, 1), (STRIKE, 1), (DEF, 0)], &[RelicId::StoneCracker]);
    fight(&mut sim, &[DUMMY]);
    assert!(combat_cards(&sim).into_iter().all(|c| sim.g.card(c).is_upgraded()));
}

#[test]
fn venerable_tea_set_gives_two_energy_in_the_combat_after_a_rest_site() {
    let mut sim = game("RR-TEA", CharacterId::Ironclad, &FIVE_DEF, &[RelicId::VenerableTeaSet]);
    fight(&mut sim, &[DUMMY]);
    assert_eq!(sim.g.combat().pcs[0].energy, 3);

    let mut sim = new_run("RR-TEA2");
    give(&mut sim, RelicId::VenerableTeaSet);
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(relic_state(&sim, RelicId::VenerableTeaSet)[0], 1);
    select_rest(&mut sim, RestOption::Heal);
    assert_eq!(sim.context(), Context::Map);
    go(&mut sim, MapPointType::Monster);
    assert_eq!(sim.g.combat().pcs[0].energy, 5);
    assert_eq!(relic_state(&sim, RelicId::VenerableTeaSet)[0], 0);
    // Only on the first turn.
    end_turns(&mut sim, 1);
    assert_eq!(sim.g.combat().pcs[0].energy, 3);
}

#[test]
fn pantograph_heals_25_before_boss_combats_only() {
    let mut sim = sandbox("RR-PANTO", &FIVE_DEF, &[RelicId::Pantograph], &[]);
    sim.g.creatures[0].hp = 10;
    fight(&mut sim, &[DUMMY]);
    assert_eq!(player_hp(&sim), 10);

    let mut sim = new_run("RR-PANTO2");
    give(&mut sim, RelicId::Pantograph);
    sim.g.creatures[0].hp = 10;
    go(&mut sim, MapPointType::Boss);
    assert_eq!(sim.g.combat().room_type, RoomType::Boss);
    assert_eq!(player_hp(&sim), 35);
}

#[test]
fn lava_lamp_tracks_blockable_unblocked_damage_to_the_player() {
    let mut sim = game("RR-LAVA0", CharacterId::Ironclad, &FIVE_DEF, &[RelicId::LavaLamp]);
    fight(&mut sim, &[DUMMY]);
    let e = enemy(&sim, 0);
    // Damage to an enemy, fully blocked damage and unblockable damage do not count.
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, e, dec!(5), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    play(&mut sim, DEF, None);
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, dec!(3), ValueProp::UNPOWERED, Some(e), None).map(|_| ()));
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, dec!(3), ValueProp::UNPOWERED | ValueProp::UNBLOCKABLE, Some(e), None).map(|_| ()));
    assert_eq!(relic_state(&sim, RelicId::LavaLamp)[0], 0);
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, dec!(30), ValueProp::UNPOWERED, Some(e), None).map(|_| ()));
    assert_eq!(relic_state(&sim, RelicId::LavaLamp)[0], 1);
}

// ------------------------------------------------------------------ pickup effects

fn max_hp_gain(relic: RelicId) -> (i32, i32, i32) {
    let mut sim = sandbox("RR-FRUIT", &FIVE_DEF, &[], &[]);
    sim.g.creatures[0].hp = 20;
    let before = sim.g.creatures[0].max_hp;
    give(&mut sim, relic);
    (sim.g.creatures[0].max_hp - before, sim.g.creatures[0].hp, sim.g.creatures[0].max_hp)
}

#[test]
fn strawberry_gives_seven_max_hp() {
    let (gain, hp, _) = max_hp_gain(RelicId::Strawberry);
    assert_eq!((gain, hp), (7, 27));
}

#[test]
fn pear_gives_ten_max_hp() {
    let (gain, hp, _) = max_hp_gain(RelicId::Pear);
    assert_eq!((gain, hp), (10, 30));
}

#[test]
fn mango_gives_fourteen_max_hp() {
    let (gain, hp, _) = max_hp_gain(RelicId::Mango);
    assert_eq!((gain, hp), (14, 34));
}

#[test]
fn lees_waffle_gives_seven_max_hp_and_heals_to_full() {
    let (gain, hp, max) = max_hp_gain(RelicId::LeesWaffle);
    assert_eq!(gain, 7);
    assert_eq!(hp, max);
}

#[test]
fn old_coin_gives_300_gold() {
    let mut sim = sandbox("RR-COIN", &FIVE_DEF, &[], &[]);
    let before = sim.g.players[0].gold;
    give(&mut sim, RelicId::OldCoin);
    assert_eq!(sim.g.players[0].gold, before + 300);
}

#[test]
fn bowler_hat_multiplies_gold_gained_by_one_and_a_quarter() {
    let mut sim = sandbox("RR-HAT", &FIVE_DEF, &[RelicId::BowlerHat], &[]);
    let before = sim.g.players[0].gold;
    // 10 * 1.25 = 12.5, truncated when added.
    sim.with_cx(|cx| PlayerCmd::gain_gold(cx, PlayerId::P0, dec!(10)));
    assert_eq!(sim.g.players[0].gold, before + 12);
    give(&mut sim, RelicId::OldCoin);
    assert_eq!(sim.g.players[0].gold, before + 12 + 375);
}

#[test]
fn dragon_fruit_gives_one_max_hp_whenever_gold_is_gained() {
    let mut sim = sandbox("RR-DRAGON", &FIVE_DEF, &[RelicId::DragonFruit], &[]);
    let before = sim.g.creatures[0].max_hp;
    sim.with_cx(|cx| PlayerCmd::gain_gold(cx, PlayerId::P0, dec!(10)));
    sim.with_cx(|cx| PlayerCmd::gain_gold(cx, PlayerId::P0, dec!(1)));
    assert_eq!(sim.g.creatures[0].max_hp, before + 2);
    // Gaining nothing is not a gain.
    sim.with_cx(|cx| PlayerCmd::gain_gold(cx, PlayerId::P0, Dec::ZERO));
    assert_eq!(sim.g.creatures[0].max_hp, before + 2);
}

#[test]
fn potion_belt_adds_two_potion_slots() {
    let mut sim = sandbox("RR-PBELT", &FIVE_DEF, &[], &[]);
    let before = sim.g.players[0].potions.len();
    give(&mut sim, RelicId::PotionBelt);
    assert_eq!(sim.g.players[0].potions.len(), before + 2);
}

fn paint_deck() -> Vec<(CardId, u8)> {
    vec![(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (CardId::Bash, 0), (DEF, 0), (DEF, 0), (DEF, 0), (CardId::Inflame, 0)]
}

#[test]
fn whetstone_upgrades_two_random_attacks() {
    let mut sim = sandbox("RR-WHET", &paint_deck(), &[], &[]);
    let niche = sim.g.rngs[Stream::Niche as usize].clone();
    give(&mut sim, RelicId::Whetstone);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded()), 2);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded() && c.ty() == CardType::Attack), 2);
    assert!(sim.g.rngs[Stream::Niche as usize] != niche);
    // Only one upgradable attack: just that one.
    let mut sim = sandbox("RR-WHET2", &[(STRIKE, 1), (STRIKE, 0), (DEF, 0)], &[], &[]);
    give(&mut sim, RelicId::Whetstone);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded()), 2);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded() && c.ty() == CardType::Skill), 0);
}

#[test]
fn war_paint_upgrades_two_random_skills() {
    let mut sim = sandbox("RR-PAINT", &paint_deck(), &[], &[]);
    let niche = sim.g.rngs[Stream::Niche as usize].clone();
    give(&mut sim, RelicId::WarPaint);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded()), 2);
    assert_eq!(deck_count(&sim, |c| c.is_upgraded() && c.ty() == CardType::Skill), 2);
    assert!(sim.g.rngs[Stream::Niche as usize] != niche);
}

#[test]
fn cauldron_offers_five_potions() {
    let mut sim = new_run("RR-CAULDRON");
    obtain_from_treasure(&mut sim, RelicId::Cauldron);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let its = items(&sim);
    assert_eq!(its.len(), 5);
    assert!(its.iter().all(|i| matches!(i, ChoiceItem::Potion(_))));
    let before = sim.g.players[0].potions.iter().flatten().count();
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.players[0].potions.iter().flatten().count(), before + 1);
    assert_eq!(items(&sim).len(), 4);
}

#[test]
fn orrery_offers_five_card_rewards_of_three() {
    let mut sim = new_run("RR-ORRERY");
    obtain_from_treasure(&mut sim, RelicId::Orrery);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let p = packs(&sim);
    assert_eq!(p.len(), 5);
    assert_eq!(items(&sim).len(), 5);
    let pool = CharacterId::Ironclad.def().card_pool;
    for pack in &p {
        assert_eq!(pack.len(), 3);
        assert!(pack.iter().all(|c| sim.g.card(*c).def().pool == pool));
    }
    // Taking a card from the first pack.
    let deck = sim.g.players[0].deck.len();
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.context(), Context::Choice(SelectKind::CardReward));
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.players[0].deck.len(), deck + 1);
    assert_eq!(packs(&sim).len(), 4);
}

#[test]
fn dollys_mirror_duplicates_a_chosen_deck_card() {
    let mut sim = new_run("RR-DOLLY");
    obtain_from_treasure(&mut sim, RelicId::DollysMirror);
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckGeneric));
    let (req, _) = sim.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (1, 1));
    assert_eq!(req.cards.len(), deck_count(&sim, |c| c.ty() != CardType::Quest));
    let picked = sim.g.card(req.cards[3]).id;
    let (deck, copies) = (sim.g.players[0].deck.len(), deck_count(&sim, |c| c.id == picked));
    sim.step(Action::Select { idx: 3 });
    assert_eq!(sim.g.players[0].deck.len(), deck + 1);
    assert_eq!(deck_count(&sim, |c| c.id == picked), copies + 1);
    assert_eq!(sim.g.card(*sim.g.players[0].deck.last().unwrap()).id, picked);
    assert_eq!(sim.context(), Context::Map);
}

/// Obtains an enchanting relic from a chest and answers its selection with the first `n` options.
fn enchant_from_treasure(seed: &str, relic: RelicId, n: u16) -> (Sim, u16, u16) {
    let mut sim = new_run(seed);
    obtain_from_treasure(&mut sim, relic);
    assert_eq!(sim.context(), Context::Choice(SelectKind::DeckForEnchantment));
    let (req, _) = sim.pending_choice().unwrap();
    let (min, max) = (req.min, req.max);
    for idx in 0..n {
        sim.step(Action::Select { idx });
    }
    if sim.context() == Context::Choice(SelectKind::DeckForEnchantment) {
        sim.step(Action::Confirm);
    }
    assert_eq!(sim.context(), Context::Map);
    (sim, min, max)
}

fn enchanted(sim: &Sim, id: EnchantmentId) -> Vec<i32> {
    sim.g.players[0].deck.iter().filter_map(|c| sim.g.card(*c).enchant.as_ref()).filter(|e| e.id == id).map(|e| e.amount).collect()
}

#[test]
fn gnarled_hammer_enchants_up_to_three_cards_with_sharp_3() {
    let (sim, min, max) = enchant_from_treasure("RR-HAMMER", RelicId::GnarledHammer, 3);
    assert_eq!((min, max), (0, 3));
    assert_eq!(enchanted(&sim, EnchantmentId::Sharp), vec![3, 3, 3]);
    // Fewer may be chosen.
    let (sim, _, _) = enchant_from_treasure("RR-HAMMER", RelicId::GnarledHammer, 1);
    assert_eq!(enchanted(&sim, EnchantmentId::Sharp), vec![3]);
}

#[test]
fn kifuda_enchants_up_to_three_cards_with_adroit_3() {
    let (sim, min, max) = enchant_from_treasure("RR-KIFUDA", RelicId::Kifuda, 3);
    assert_eq!((min, max), (0, 3));
    assert_eq!(enchanted(&sim, EnchantmentId::Adroit), vec![3, 3, 3]);
}

#[test]
fn punch_dagger_enchants_one_card_with_momentum_5() {
    let (sim, min, max) = enchant_from_treasure("RR-DAGGER", RelicId::PunchDagger, 1);
    assert_eq!((min, max), (1, 1));
    assert_eq!(enchanted(&sim, EnchantmentId::Momentum), vec![5]);
}

#[test]
fn royal_stamp_enchants_one_card_with_royally_approved() {
    let base = new_run("RR-STAMP");
    let niche = base.g.rngs[Stream::Niche as usize].clone();
    let (sim, min, max) = enchant_from_treasure("RR-STAMP", RelicId::RoyalStamp, 1);
    assert_eq!((min, max), (1, 1));
    assert_eq!(enchanted(&sim, EnchantmentId::RoyallyApproved), vec![1]);
    // The candidate list is shuffled with the Niche stream.
    assert!(sim.g.rngs[Stream::Niche as usize] != niche);
}

// ------------------------------------------------------------------ rewards

#[test]
fn amethyst_aubergine_adds_fifteen_gold_to_combat_rewards() {
    let mut sim = new_run("RR-AUBERGINE");
    give(&mut sim, RelicId::AmethystAubergine);
    win_room(&mut sim, MapPointType::Monster);
    let g = golds(&sim);
    assert_eq!(g.len(), 2, "{:?}", items(&sim));
    assert!(g.contains(&15));
    // Not in a treasure room.
    assert_eq!(sim.g.act_index, 0);
    let mut sim = new_run("RR-AUBERGINE2");
    give(&mut sim, RelicId::AmethystAubergine);
    sim.g.run_mut().shared_bag.deques = vec![(RelicRarity::Common, vec![RelicId::Strawberry]), (RelicRarity::Uncommon, vec![RelicId::Strawberry]), (RelicRarity::Rare, vec![RelicId::Strawberry])];
    go(&mut sim, MapPointType::Treasure);
    sim.step(Action::Skip);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn prayer_wheel_adds_a_second_card_reward_after_normal_combats() {
    let mut sim = new_run("RR-WHEEL");
    give(&mut sim, RelicId::PrayerWheel);
    win_room(&mut sim, MapPointType::Monster);
    let p = packs(&sim);
    assert_eq!(p.len(), 2);
    assert!(p.iter().all(|pack| pack.len() == 3));
    // Elites are unaffected.
    let mut sim = new_run("RR-WHEEL2");
    give(&mut sim, RelicId::PrayerWheel);
    win_room(&mut sim, MapPointType::Elite);
    assert_eq!(packs(&sim).len(), 1);
}

#[test]
fn white_star_adds_a_boss_card_reward_after_elites() {
    let mut sim = new_run("RR-STAR");
    give(&mut sim, RelicId::WhiteStar);
    win_room(&mut sim, MapPointType::Elite);
    let p = packs(&sim);
    assert_eq!(p.len(), 2);
    // Boss odds: every card is Rare.
    assert!(p.iter().any(|pack| pack.len() == 3 && pack.iter().all(|c| sim.g.card(*c).rarity() == CardRarity::Rare)));
    // Normal combats are unaffected.
    let mut sim = new_run("RR-STAR2");
    give(&mut sim, RelicId::WhiteStar);
    win_room(&mut sim, MapPointType::Monster);
    assert_eq!(packs(&sim).len(), 1);
}

#[test]
fn white_beast_statue_forces_a_potion_reward_after_every_combat() {
    for seed in ["RR-BEAST1", "RR-BEAST2", "RR-BEAST3", "RR-BEAST4", "RR-BEAST5"] {
        let mut sim = new_run(seed);
        give(&mut sim, RelicId::WhiteBeastStatue);
        assert!(hook::should_force_potion_reward(&sim.g, PlayerId::P0, RoomType::Monster));
        assert!(hook::should_force_potion_reward(&sim.g, PlayerId::P0, RoomType::Elite));
        assert!(hook::should_force_potion_reward(&sim.g, PlayerId::P0, RoomType::Boss));
        assert!(!hook::should_force_potion_reward(&sim.g, PlayerId::P0, RoomType::Treasure));
        win_room(&mut sim, MapPointType::Monster);
        assert_eq!(items(&sim).iter().filter(|i| matches!(i, ChoiceItem::Potion(_))).count(), 1, "{seed}");
    }
}

#[test]
fn lasting_candy_adds_a_power_card_to_every_second_combat_reward() {
    let mut sim = new_run("RR-CANDY");
    give(&mut sim, RelicId::LastingCandy);
    let me = sim.g.get_relic_of(PlayerId::P0, RelicId::LastingCandy).unwrap();
    win_room(&mut sim, MapPointType::Monster);
    assert_eq!(relic_state(&sim, RelicId::LastingCandy)[0], 1);
    assert_eq!(relic_b(RelicId::LastingCandy).display_amount(&sim.g, me), Some(1));
    assert_eq!(packs(&sim)[0].len(), 3);
    while sim.context() != Context::Map {
        sim.step(Action::Skip);
    }
    win_room(&mut sim, MapPointType::Monster);
    assert_eq!(relic_state(&sim, RelicId::LastingCandy)[0], 2);
    assert_eq!(relic_b(RelicId::LastingCandy).display_amount(&sim.g, me), Some(0));
    let pack = packs(&sim)[0].clone();
    assert_eq!(pack.len(), 4);
    assert_eq!(sim.g.card(pack[3]).ty(), CardType::Power);
    // The extra card is not one of the three already offered.
    assert!(pack[..3].iter().all(|c| sim.g.card(*c).id != sim.g.card(pack[3]).id));
}

#[test]
fn lava_lamp_upgrades_card_rewards_when_no_damage_was_taken() {
    let mut sim = new_run("RR-LAVA");
    give(&mut sim, RelicId::LavaLamp);
    let hp = player_hp(&sim);
    win_room(&mut sim, MapPointType::Monster);
    assert_eq!(player_hp(&sim), hp, "the test needs a combat won without taking damage");
    let pack = packs(&sim)[0].clone();
    assert_eq!(pack.len(), 3);
    assert!(pack.iter().all(|c| sim.g.card(*c).is_upgraded()));
}

#[test]
fn lava_lamp_does_nothing_after_taking_damage() {
    let mut sim = new_run("RR-LAVA");
    give(&mut sim, RelicId::LavaLamp);
    go(&mut sim, MapPointType::Monster);
    let e = enemy(&sim, 0);
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, dec!(4), ValueProp::UNPOWERED, Some(e), None).map(|_| ()));
    win_combat(&mut sim);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let pack = packs(&sim)[0].clone();
    assert!(pack.iter().all(|c| !sim.g.card(*c).is_upgraded()));
}

fn egg_rewards(seed: &str, egg: RelicId, ty: CardType) {
    // Find a reward containing a card of the egg's type.
    for i in 0..12 {
        let mut sim = new_run(&format!("{seed}{i}"));
        give(&mut sim, egg);
        win_room(&mut sim, MapPointType::Monster);
        let pack = packs(&sim)[0].clone();
        assert_eq!(pack.len(), 3);
        for c in &pack {
            assert_eq!(sim.g.card(*c).is_upgraded(), sim.g.card(*c).ty() == ty, "{:?}", sim.g.card(*c).id);
        }
        let Some(pos) = pack.iter().position(|c| sim.g.card(*c).ty() == ty) else { continue };
        // Taking it puts the upgraded card in the deck.
        let id = sim.g.card(pack[pos]).id;
        select_where(&mut sim, |it| matches!(it, ChoiceItem::CardPack(_)));
        sim.step(Action::Select { idx: pos as u16 });
        let last = *sim.g.players[0].deck.last().unwrap();
        assert_eq!(sim.g.card(last).id, id);
        assert_eq!(sim.g.card(last).upgrade, 1);
        return;
    }
    panic!("no reward with a {ty:?} card found");
}

/// Adds a fresh copy of `id` to the deck through the normal command and returns its upgrade level.
fn add_to_deck(sim: &mut Sim, id: CardId, upgrades: u8) -> u8 {
    sim.with_cx(|cx| {
        let c = run::create_card(cx.g, PlayerId::P0, id);
        for _ in 0..upgrades {
            CardCmd::upgrade(cx.g, c);
        }
        CardPileCmd::add_to(cx, c, PileType::Deck).map(|_| ())
    });
    let last = *sim.g.players[0].deck.last().unwrap();
    assert_eq!(sim.g.card(last).id, id);
    sim.g.card(last).upgrade
}

#[test]
fn molten_egg_upgrades_attacks() {
    egg_rewards("RR-MOLTEN", RelicId::MoltenEgg, CardType::Attack);
    let mut sim = new_run("RR-MOLTEN-ADD");
    give(&mut sim, RelicId::MoltenEgg);
    assert_eq!(add_to_deck(&mut sim, STRIKE, 0), 1);
    assert_eq!(add_to_deck(&mut sim, STRIKE, 1), 1);
    assert_eq!(add_to_deck(&mut sim, DEF, 0), 0);
    assert_eq!(add_to_deck(&mut sim, CardId::Inflame, 0), 0);
}

#[test]
fn toxic_egg_upgrades_skills() {
    egg_rewards("RR-TOXIC", RelicId::ToxicEgg, CardType::Skill);
    let mut sim = new_run("RR-TOXIC-ADD");
    give(&mut sim, RelicId::ToxicEgg);
    assert_eq!(add_to_deck(&mut sim, DEF, 0), 1);
    assert_eq!(add_to_deck(&mut sim, STRIKE, 0), 0);
    assert_eq!(add_to_deck(&mut sim, CardId::Inflame, 0), 0);
}

#[test]
fn frozen_egg_upgrades_powers() {
    egg_rewards("RR-FROZEN", RelicId::FrozenEgg, CardType::Power);
    let mut sim = new_run("RR-FROZEN-ADD");
    give(&mut sim, RelicId::FrozenEgg);
    assert_eq!(add_to_deck(&mut sim, CardId::Inflame, 0), 1);
    assert_eq!(add_to_deck(&mut sim, STRIKE, 0), 0);
    assert_eq!(add_to_deck(&mut sim, DEF, 0), 0);
}

#[test]
fn eggs_upgrade_merchant_cards_of_their_type() {
    let mut sim = new_run("RR-EGGSHOP");
    give(&mut sim, RelicId::MoltenEgg);
    give(&mut sim, RelicId::ToxicEgg);
    sim.g.players[0].gold = 999;
    go(&mut sim, MapPointType::Shop);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    let cards: Vec<CardUid> = shop_entries(&sim)
        .iter()
        .filter_map(|(e, _)| match e {
            ShopEntryInfo::Card { card, .. } => Some(*card),
            _ => None,
        })
        .collect();
    assert_eq!(cards.len(), 7);
    for c in &cards {
        let ci = sim.g.card(*c);
        let expect = matches!(ci.ty(), CardType::Attack | CardType::Skill);
        assert_eq!(ci.is_upgraded(), expect, "{:?}", ci.id);
    }
    // Buying the first card (an Attack) adds the upgraded card.
    let id = sim.g.card(cards[0]).id;
    sim.step(Action::Select { idx: 0 });
    let last = *sim.g.players[0].deck.last().unwrap();
    assert_eq!((sim.g.card(last).id, sim.g.card(last).upgrade), (id, 1));
}

#[test]
fn wing_charm_enchants_one_reward_card_with_swift_1() {
    let mut sim = new_run("RR-WING");
    give(&mut sim, RelicId::WingCharm);
    let niche = sim.g.rngs[Stream::Niche as usize].clone();
    win_room(&mut sim, MapPointType::Monster);
    let pack = packs(&sim)[0].clone();
    let swift: Vec<i32> = pack.iter().filter_map(|c| sim.g.card(*c).enchant.as_ref()).filter(|e| e.id == EnchantmentId::Swift).map(|e| e.amount).collect();
    assert_eq!(swift, vec![1]);
    assert!(sim.g.rngs[Stream::Niche as usize] != niche);
}

#[test]
fn dingy_rug_adds_the_colorless_pool_to_card_rewards() {
    let mut sim = new_run("RR-RUG");
    give(&mut sim, RelicId::DingyRug);
    let ironclad = CharacterId::Ironclad.def().card_pool.unwrap();
    let modify = |sim: &mut Sim, o: CardCreationOptions| {
        sim.with_cx(|cx| {
            let mut o = o;
            hook::modify_card_reward_creation_options(cx, PlayerId::P0, &mut o)?;
            Ok(o)
        })
    };
    let base = CardCreationOptions::for_room(&sim.g, PlayerId::P0, RoomType::Monster);
    // A card reward: colorless is appended, the filter is kept.
    let o = modify(&mut sim, base.clone().with_flags(CardCreationFlags::IS_CARD_REWARD));
    assert_eq!(o.card_pools, vec![ironclad, CardPoolId::ColorlessCardPool]);
    assert_eq!(o.filter, CardFilter::None);
    assert!(o.custom_pool.is_none());
    // Applying it again changes nothing.
    let o2 = modify(&mut sim, o.clone());
    assert_eq!(o2, o);
    // Not a card reward / pool modifications disabled / custom pool: untouched.
    assert_eq!(modify(&mut sim, base.clone()), base);
    let locked = base.clone().with_flags(CardCreationFlags::IS_CARD_REWARD | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
    assert_eq!(modify(&mut sim, locked.clone()), locked);
    let custom = CardCreationOptions::custom(vec![STRIKE], CardCreationSource::Other, CardRarityOddsType::Uniform).with_flags(CardCreationFlags::IS_CARD_REWARD);
    assert_eq!(modify(&mut sim, custom.clone()), custom);
}

// ------------------------------------------------------------------ map

#[test]
fn juzu_bracelet_removes_monsters_from_unknown_rooms() {
    let mut sim = new_run("RR-JUZU");
    let all = vec![RoomType::Monster, RoomType::Elite, RoomType::Treasure, RoomType::Shop, RoomType::Event];
    assert_eq!(hook::modify_unknown_map_point_room_types(&sim.g, all.clone()), all);
    give(&mut sim, RelicId::JuzuBracelet);
    let got = hook::modify_unknown_map_point_room_types(&sim.g, all);
    assert_eq!(got, vec![RoomType::Elite, RoomType::Treasure, RoomType::Shop, RoomType::Event]);
    // Even with monster odds certain, an unknown room is never a monster room.
    sim.g.run_mut().unknown_odds[0] = 1.0f32.to_bits();
    go(&mut sim, MapPointType::Unknown);
    assert_ne!(sim.g.run().room_type, RoomType::Monster);
}

#[test]
fn planisphere_heals_five_on_entering_unknown_map_points() {
    let mut sim = new_run("RR-PLANI");
    give(&mut sim, RelicId::Planisphere);
    sim.g.creatures[0].hp = 10;
    // Make the unknown point a monster room so nothing else touches HP on entry.
    sim.g.run_mut().unknown_odds[0] = 1.0f32.to_bits();
    go(&mut sim, MapPointType::Unknown);
    assert_eq!(sim.g.run().room_type, RoomType::Monster);
    assert_eq!(player_hp(&sim), 15);
    // A known point does not heal.
    let mut sim = new_run("RR-PLANI");
    give(&mut sim, RelicId::Planisphere);
    sim.g.creatures[0].hp = 10;
    go(&mut sim, MapPointType::Monster);
    assert_eq!(player_hp(&sim), 10);
}

// ------------------------------------------------------------------ shop

#[test]
fn meal_ticket_heals_fifteen_on_entering_a_shop() {
    let mut sim = new_run("RR-MEAL");
    give(&mut sim, RelicId::MealTicket);
    sim.g.creatures[0].hp = 10;
    go(&mut sim, MapPointType::Shop);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    assert_eq!(player_hp(&sim), 25);
    // Other rooms do not heal.
    let mut sim = new_run("RR-MEAL");
    give(&mut sim, RelicId::MealTicket);
    sim.g.creatures[0].hp = 10;
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(player_hp(&sim), 10);
}

fn shop_with(seed: &str, relics: &[RelicId]) -> Sim {
    let mut sim = new_run(seed);
    for r in relics {
        give(&mut sim, *r);
    }
    sim.g.players[0].gold = 5000;
    go(&mut sim, MapPointType::Shop);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Shop));
    sim
}

#[test]
fn membership_card_halves_merchant_prices() {
    let sim = shop_with("RR-MEMBER", &[RelicId::MembershipCard]);
    let (entries, base) = (shop_entries(&sim), shop_base_costs(&sim));
    assert_eq!(entries.len(), 14);
    assert_eq!(entries.len(), base.len());
    for ((_, cost), base) in entries.iter().zip(&base) {
        assert_eq!(*cost, base / 2);
    }
    assert_eq!(entries.last().unwrap(), &(ShopEntryInfo::CardRemoval, 37));
    assert!(base.iter().any(|b| b % 2 == 1), "no odd price to exercise truncation");
}

#[test]
fn the_courier_discounts_twenty_percent_and_restocks_purchases() {
    let mut sim = shop_with("RR-COURIER", &[RelicId::TheCourier]);
    let (entries, base) = (shop_entries(&sim), shop_base_costs(&sim));
    for ((_, cost), base) in entries.iter().zip(&base) {
        assert_eq!(*cost, base * 4 / 5);
    }
    assert_eq!(entries.last().unwrap(), &(ShopEntryInfo::CardRemoval, 60));
    // Buying a card restocks its slot with a different card that is not on sale.
    let ShopEntryInfo::Card { card: bought, .. } = entries[0].0 else { panic!("not a card") };
    let (gold, deck) = (sim.g.players[0].gold, sim.g.players[0].deck.len());
    sim.step(Action::Select { idx: 0 });
    assert_eq!(sim.g.players[0].gold, gold - entries[0].1);
    assert_eq!(sim.g.players[0].deck.len(), deck + 1);
    let after = shop_entries(&sim);
    assert_eq!(after.len(), 14);
    let ShopEntryInfo::Card { card: restocked, on_sale, .. } = after[0].0 else { panic!("not a card") };
    assert_ne!(sim.g.card(restocked).id, sim.g.card(bought).id);
    assert!(!on_sale);
    assert_eq!(sim.g.card(restocked).ty(), CardType::Attack);
    // Potions are restocked too.
    let pos = after.iter().position(|(e, _)| matches!(e, ShopEntryInfo::Potion(_))).unwrap();
    sim.step(Action::Select { idx: pos as u16 });
    assert_eq!(shop_entries(&sim).iter().filter(|(e, _)| matches!(e, ShopEntryInfo::Potion(_))).count(), 3);

    // Without the relic the slot stays empty.
    let mut sim = shop_with("RR-COURIER", &[]);
    sim.step(Action::Select { idx: 0 });
    assert_eq!(shop_entries(&sim).len(), 13);
}

#[test]
fn membership_card_and_the_courier_stack() {
    let sim = shop_with("RR-BOTH", &[RelicId::MembershipCard, RelicId::TheCourier]);
    let (entries, base) = (shop_entries(&sim), shop_base_costs(&sim));
    for ((_, cost), base) in entries.iter().zip(&base) {
        assert_eq!(*cost, base * 2 / 5);
    }
}

// ------------------------------------------------------------------ rest site

#[test]
fn eternal_feather_heals_three_per_five_deck_cards_at_rest_sites() {
    let mut sim = new_run("RR-FEATHER");
    give(&mut sim, RelicId::EternalFeather);
    sim.g.creatures[0].hp = 1;
    while sim.g.players[0].deck.len() < 14 {
        run::add_starting_card(&mut sim.g, PlayerId::P0, STRIKE);
    }
    let n = sim.g.players[0].deck.len() as i32;
    assert!((14..20).contains(&n) || n / 5 >= 2);
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(sim.context(), Context::Choice(SelectKind::RestSite));
    assert_eq!(player_hp(&sim), 1 + 3 * (n / 5));
}

#[test]
fn regal_pillow_adds_fifteen_to_the_rest_site_heal() {
    let mut sim = new_run("RR-PILLOW");
    give(&mut sim, RelicId::RegalPillow);
    sim.g.creatures[0].hp = 1;
    let max = sim.g.creatures[0].max_hp;
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(rest::heal_amount(&sim.g, PlayerId::P0), Dec::from_i32(max) * dec!(0.3) + dec!(15));
    select_rest(&mut sim, RestOption::Heal);
    // 30% of max HP (truncated together with the bonus) + 15.
    assert_eq!(player_hp(&sim), 1 + (max * 3 + 150) / 10);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn miniature_tent_keeps_the_other_rest_site_options() {
    let mut sim = new_run("RR-TENT");
    give(&mut sim, RelicId::MiniatureTent);
    sim.g.creatures[0].hp = 1;
    go(&mut sim, MapPointType::RestSite);
    select_rest(&mut sim, RestOption::Heal);
    assert_eq!(sim.context(), Context::Choice(SelectKind::RestSite));
    assert_eq!(rest_options(&sim), vec![RestOption::Smith { count: 1 }]);
    let upgraded = deck_count(&sim, |c| c.is_upgraded());
    select_rest(&mut sim, RestOption::Smith { count: 1 });
    while sim.context() != Context::Map {
        let a = sim.legal_actions().iter().copied().find(|a| !matches!(a, Action::Skip)).expect("an action");
        sim.step(a);
    }
    assert_eq!(deck_count(&sim, |c| c.is_upgraded()), upgraded + 1);

    // Without it, one option ends the visit.
    let mut sim = new_run("RR-TENT");
    go(&mut sim, MapPointType::RestSite);
    select_rest(&mut sim, RestOption::Heal);
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn shovel_adds_dig_which_gives_a_relic() {
    let mut sim = new_run("RR-SHOVEL");
    give(&mut sim, RelicId::Shovel);
    go(&mut sim, MapPointType::RestSite);
    assert_eq!(rest_options(&sim), vec![RestOption::Heal, RestOption::Smith { count: 1 }, RestOption::Dig]);
    // Make the dug relic one without a pickup choice.
    let mut sim = new_run("RR-SHOVEL");
    give(&mut sim, RelicId::Shovel);
    sim.g.players[0].relic_bag.deques =
        vec![(RelicRarity::Common, vec![RelicId::Strawberry]), (RelicRarity::Uncommon, vec![RelicId::Pear]), (RelicRarity::Rare, vec![RelicId::Mango])];
    let relics = sim.g.players[0].relics.len();
    go(&mut sim, MapPointType::RestSite);
    select_rest(&mut sim, RestOption::Dig);
    assert_eq!(sim.g.players[0].relics.len(), relics + 1);
    assert!(matches!(sim.g.players[0].relics.last().unwrap().id, RelicId::Strawberry | RelicId::Pear | RelicId::Mango));
    assert_eq!(sim.context(), Context::Map);
}

#[test]
fn tiny_mailbox_adds_two_potions_to_the_rest_site_heal() {
    let mut sim = new_run("RR-MAIL");
    give(&mut sim, RelicId::TinyMailbox);
    sim.g.creatures[0].hp = 1;
    go(&mut sim, MapPointType::RestSite);
    select_rest(&mut sim, RestOption::Heal);
    assert_eq!(sim.context(), Context::Choice(SelectKind::Rewards));
    let its = items(&sim);
    assert_eq!(its.len(), 2);
    assert!(its.iter().all(|i| matches!(i, ChoiceItem::Potion(_))));
    // Smithing gives nothing.
    let mut sim = new_run("RR-MAIL");
    give(&mut sim, RelicId::TinyMailbox);
    go(&mut sim, MapPointType::RestSite);
    select_rest(&mut sim, RestOption::Smith { count: 1 });
    while matches!(sim.context(), Context::Choice(k) if k != SelectKind::Rewards) {
        let a = sim.legal_actions().iter().copied().find(|a| !matches!(a, Action::Skip)).expect("an action");
        sim.step(a);
    }
    assert_eq!(sim.context(), Context::Map);
}

// ------------------------------------------------------------------ IsAllowed

#[test]
fn relics_limited_to_before_the_act_3_treasure_chest() {
    let mut sim = new_run("RR-ALLOWED");
    let limited = [
        RelicId::AmethystAubergine,
        RelicId::BowlerHat,
        RelicId::DragonFruit,
        RelicId::FrozenEgg,
        RelicId::MoltenEgg,
        RelicId::ToxicEgg,
        RelicId::Girya,
        RelicId::JuzuBracelet,
        RelicId::LastingCandy,
        RelicId::MealTicket,
        RelicId::OldCoin,
        RelicId::Planisphere,
        RelicId::Shovel,
        RelicId::WhiteBeastStatue,
        RelicId::WhiteStar,
    ];
    let unlimited = [RelicId::Vajra, RelicId::Mango, RelicId::TheCourier, RelicId::PrayerWheel, RelicId::Cauldron];
    // TotalFloor < 41
    sim.g.total_floor = 40;
    assert!(limited.iter().chain(&unlimited).all(|r| relic_b(*r).is_allowed(&sim.g)));
    sim.g.total_floor = 41;
    for r in limited {
        assert!(!relic_b(r).is_allowed(&sim.g), "{r:?}");
    }
    assert!(unlimited.iter().all(|r| relic_b(*r).is_allowed(&sim.g)));
}
