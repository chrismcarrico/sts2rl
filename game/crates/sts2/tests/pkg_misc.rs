//! Package `misc`: shared potions, card enchantments, card afflictions and the powers only they use.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, CardCmd, CardPileCmd, CreatureCmd, Dec};
use sts2::core::registry::potion_b;
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;
const BASH: CardId = CardId::Bash;

// ------------------------------------------------------------------ helpers

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// `first` followed by `n` copies of `rest`.
fn deck(first: CardId, rest: CardId, n: usize) -> Vec<(CardId, u8)> {
    let mut d = vec![(first, 0)];
    d.extend(of(rest, n));
    d
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].energy
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pcs[0].pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
}

/// Plays the first copy of `id`, at the first enemy if it needs a target.
fn go(sim: &mut Sim, id: CardId) {
    let u = find(sim, PileType::Hand, id);
    let t = if card::target_type(&sim.g, u) == TargetType::AnyEnemy { Some(e0(sim)) } else { None };
    play(sim, id, t);
}

/// Damage the first enemy takes while `f` runs.
fn dealt(sim: &mut Sim, f: impl FnOnce(&mut Sim)) -> i32 {
    let e = e0(sim);
    let before = hp(sim, e);
    f(sim);
    before - hp(sim, e)
}

/// An Ironclad game (not yet fighting) whose first deck card carries `ench`.
fn enchanted_game(cards: &[(CardId, u8)], ench: EnchantmentId, amount: i32) -> Sim {
    let mut s = game("MISC", CharacterId::Ironclad, cards, &[]);
    let c = s.g.players[0].deck[0];
    CardCmd::enchant(&mut s.g, ench, c, Dec::from_i32(amount));
    s
}

/// `enchanted_game` in a fight against one Big Dummy.
fn enchanted(cards: &[(CardId, u8)], ench: EnchantmentId, amount: i32) -> Sim {
    let mut s = enchanted_game(cards, ench, amount);
    fight(&mut s, &[DUMMY]);
    s
}

fn can_enchant(ench: EnchantmentId, id: CardId) -> bool {
    let s = game("MISC", CharacterId::Ironclad, &[(id, 0)], &[]);
    CardCmd::can_enchant(&s.g, ench, s.g.players[0].deck[0])
}

fn ench_of(sim: &Sim, c: CardUid) -> &EnchantInst {
    sim.g.card(c).enchant.as_ref().expect("enchanted")
}

fn with_potions(potions: &[PotionId], cards: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("POT", CharacterId::Ironclad);
    spec.deck = Some(cards.to_vec());
    spec.relics = Some(Vec::new());
    spec.potions = potions.to_vec();
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, monsters);
    s
}

fn with_potion(potion: PotionId, cards: &[(CardId, u8)]) -> Sim {
    with_potions(&[potion], cards, &[DUMMY])
}

/// Uses the potion in slot 0 on the player.
fn drink(sim: &mut Sim) {
    sim.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert!(sim.g.players[0].potions[0].is_none(), "the potion is consumed");
}

/// Throws the potion in slot 0 at the first enemy.
fn throw(sim: &mut Sim) {
    let e = e0(sim);
    sim.step(Action::UsePotion { slot: 0, target: Some(e) });
    assert!(sim.g.players[0].potions[0].is_none(), "the potion is consumed");
}

/// Uses the untargeted potion in slot 0.
fn splash(sim: &mut Sim) {
    sim.step(Action::UsePotion { slot: 0, target: None });
    assert!(sim.g.players[0].potions[0].is_none(), "the potion is consumed");
}

fn afflict(sim: &mut Sim, id: AfflictionId, c: CardUid, amount: i32) -> bool {
    sim.with_cx(|cx| CardCmd::afflict(cx, id, c, Dec::from_i32(amount)))
}

fn affliction(sim: &Sim, c: CardUid) -> Option<(AfflictionId, i32)> {
    sim.g.card(c).afflict.map(|a| (a.id, a.amount))
}

fn local_cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost_with_modifiers(&sim.g, c, true, false)
}

// ------------------------------------------------------------------ enchantments

#[test]
fn adroit_gains_block_equal_to_its_amount_when_played() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Adroit, 3);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    assert_eq!(block(&s, P), 3);
    // The block is a powered card block (`ValueProp.Move`): Dexterity and Frail apply.
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Adroit, 3);
    apply_power(&mut s, P, PowerId::DexterityPower, 2);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 3, "(3 + 2) * 0.75 = 3.75");
}

#[test]
fn clone_is_a_plain_marker() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Clone, 4);
    let c = find(&s, PileType::Hand, STRIKE);
    assert_eq!((ench_of(&s, c).id, ench_of(&s, c).amount), (EnchantmentId::Clone, 4));
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    assert_eq!(block(&s, P), 0);
    assert_eq!(ench_of(&s, c).amount, 4);
    // Not stackable: an enchanted card cannot be enchanted again.
    assert!(!CardCmd::can_enchant(&s.g, EnchantmentId::Clone, s.g.players[0].deck[0]));
    assert!(CardCmd::can_enchant(&s.g, EnchantmentId::Clone, s.g.players[0].deck[1]));
}

#[test]
fn corrupted_multiplies_damage_and_hurts_the_owner() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Corrupted, 1);
    go(&mut s, DEF);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 9, "6 * 1.5");
    assert_eq!(player_hp(&s), 80 - 2, "2 unblockable damage");
    assert_eq!(block(&s, P), 5);
    // Fractional: (6 * 1.5) * 0.75 = 6.75.
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Corrupted, 1);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    assert!(can_enchant(EnchantmentId::Corrupted, STRIKE));
    assert!(!can_enchant(EnchantmentId::Corrupted, DEF));
}

#[test]
fn glam_replays_once_per_combat() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Glam, 1);
    let c = find(&s, PileType::Hand, STRIKE);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12, "played twice");
    assert!(ench_of(&s, c).disabled);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6, "used this combat");
    // The deck copy is untouched, so the next combat replays again.
    assert!(!ench_of(&s, s.g.players[0].deck[0]).disabled);
    assert_eq!(ench_of(&s, s.g.players[0].deck[0]).state, [0, 0]);
}

#[test]
fn goopy_exhausts_and_grows_permanently() {
    let mut s = enchanted(&deck(DEF, STRIKE, 4), EnchantmentId::Goopy, 3);
    let c = find(&s, PileType::Hand, DEF);
    assert!(card::has_keyword(&s.g, c, Keywords::EXHAUST));
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5 + 2, "Amount - 1 extra block");
    assert_eq!(s.g.card(c).pile, PileType::Exhaust);
    assert_eq!(ench_of(&s, c).amount, 4);
    assert_eq!(ench_of(&s, s.g.players[0].deck[0]).amount, 4, "the deck version grows too");
    // A fresh Goopy (amount 1) adds nothing the first time.
    let mut s = enchanted(&deck(DEF, STRIKE, 4), EnchantmentId::Goopy, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5);
    assert!(can_enchant(EnchantmentId::Goopy, DEF));
    assert!(!can_enchant(EnchantmentId::Goopy, STRIKE));
    assert!(!can_enchant(EnchantmentId::Goopy, CardId::Impervious));
}

#[test]
fn imbued_starts_at_the_bottom_and_plays_itself_on_turn_one() {
    let mut s = enchanted(&deck(DEF, STRIKE, 6), EnchantmentId::Imbued, 1);
    assert_eq!(block(&s, P), 5, "auto-played before the first play phase");
    assert_eq!(en(&s), 3, "for free");
    assert_eq!(hand_ids(&s), vec![STRIKE; 5]);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![DEF]);
    // Not again on later turns.
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
    assert!(can_enchant(EnchantmentId::Imbued, DEF));
    assert!(!can_enchant(EnchantmentId::Imbued, STRIKE));
}

#[test]
fn inky_adds_damage_and_weak() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Inky, 1);
    let e = e0(&s);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 7);
    assert_eq!(power(&s, e, PowerId::WeakPower), 1);
    // A card that targets all enemies weakens every hittable enemy.
    let mut s = enchanted_game(&deck(CardId::Thunderclap, DEF, 4), EnchantmentId::Inky, 1);
    fight(&mut s, &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    let base = s.g.card(find(&s, PileType::Hand, CardId::Thunderclap)).var(Var::Damage).trunc_i32();
    go(&mut s, CardId::Thunderclap);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (base + 1, base + 1));
    assert_eq!((power(&s, a, PowerId::WeakPower), power(&s, b, PowerId::WeakPower)), (1, 1));
}

#[test]
fn instinct_doubles_attack_damage() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Instinct, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12);
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Instinct, 1);
    apply_power(&mut s, P, PowerId::StrengthPower, 1);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 9, "(6 * 2 + 1) * 0.75 = 9.75");
    assert!(!can_enchant(EnchantmentId::Instinct, DEF));
}

#[test]
fn momentum_adds_its_amount_after_every_play() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Momentum, 2);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 8);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 10);
    assert_eq!(ench_of(&s, s.g.players[0].deck[0]).state, [0, 0], "the extra damage lasts one combat");
    assert!(!can_enchant(EnchantmentId::Momentum, DEF));
}

#[test]
fn nimble_adds_block() {
    let mut s = enchanted(&deck(DEF, STRIKE, 4), EnchantmentId::Nimble, 2);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 7);
    let mut s = enchanted(&deck(DEF, STRIKE, 4), EnchantmentId::Nimble, 2);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5, "(5 + 2) * 0.75 = 5.25");
    assert!(can_enchant(EnchantmentId::Nimble, DEF));
    assert!(!can_enchant(EnchantmentId::Nimble, STRIKE), "Strike does not gain block");
}

#[test]
fn perfect_fit_goes_on_top_after_a_reshuffle() {
    for seed in ["PF1", "PF2", "PF3", "PF4"] {
        let mut s = game(seed, CharacterId::Ironclad, &deck(DEF, STRIKE, 9), &[]);
        let c = s.g.players[0].deck[0];
        CardCmd::enchant(&mut s.g, EnchantmentId::PerfectFit, c, Dec::ONE);
        fight(&mut s, &[DUMMY]);
        // Ten cards: two turns empty the draw pile, the third starts with a shuffle.
        end_turns(&mut s, 2);
        assert_eq!(s.g.combat().turn_number, 3);
        assert_eq!(hand_ids(&s)[0], DEF, "seed {seed}: drawn first after the shuffle");
    }
}

#[test]
fn perfect_fit_ignores_the_initial_shuffle() {
    // With 4 seeds and a 10 card deck the enchanted card is not first every time unless something moves it.
    let mut first = 0;
    for seed in ["PF1", "PF2", "PF3", "PF4"] {
        let mut s = game(seed, CharacterId::Ironclad, &deck(DEF, STRIKE, 9), &[]);
        let c = s.g.players[0].deck[0];
        CardCmd::enchant(&mut s.g, EnchantmentId::PerfectFit, c, Dec::ONE);
        fight(&mut s, &[DUMMY]);
        if hand_ids(&s)[0] == DEF {
            first += 1;
        }
    }
    assert!(first < 4);
}

#[test]
fn royally_approved_is_innate_and_retained() {
    let mut s = enchanted(&deck(DEF, STRIKE, 9), EnchantmentId::RoyallyApproved, 1);
    let c = find(&s, PileType::Hand, DEF);
    assert!(card::has_keyword(&s.g, c, Keywords::INNATE) && card::has_keyword(&s.g, c, Keywords::RETAIN));
    end_turns(&mut s, 1);
    assert_eq!(s.g.card(c).pile, PileType::Hand, "retained");
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    assert!(can_enchant(EnchantmentId::RoyallyApproved, STRIKE));
    assert!(!can_enchant(EnchantmentId::RoyallyApproved, CardId::Inflame));
}

#[test]
fn sharp_adds_damage() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Sharp, 3);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 9);
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Sharp, 3);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 13, "(6 + 3) * 1.5 = 13.5");
    assert!(!can_enchant(EnchantmentId::Sharp, DEF));
}

#[test]
fn slither_randomizes_the_cost_when_drawn() {
    let mut s = enchanted(&deck(BASH, DEF, 4), EnchantmentId::Slither, 1);
    let c = find(&s, PileType::Hand, BASH);
    // Put it back on top of the draw pile and draw it again: one `CombatEnergyCosts.NextInt(4)`.
    let mut rng = s.g.rng(Stream::CombatEnergyCosts).clone();
    s.with_cx(|cx| {
        CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        CardPileCmd::draw_one(cx, PlayerId::P0)?;
        Ok(())
    });
    let expected = rng.next_int(4);
    assert!((0..4).contains(&expected));
    assert_eq!(local_cost(&s, c), expected);
    assert_eq!(s.g.rng(Stream::CombatEnergyCosts).clone().next_int(4), rng.next_int(4), "exactly one draw from the stream");
    // The opening hand draw rolled a cost as well (`AfterCardDrawn` fires for it).
    let s = enchanted(&deck(BASH, DEF, 4), EnchantmentId::Slither, 1);
    let c = find(&s, PileType::Hand, BASH);
    assert!((0..4).contains(&local_cost(&s, c)));
    assert!(s.g.card(c).cost.has_local_modifiers());
    assert!(can_enchant(EnchantmentId::Slither, BASH));
    assert!(!can_enchant(EnchantmentId::Slither, CardId::Whirlwind), "X-cost cards cannot slither");
}

#[test]
fn slumbering_essence_gets_cheaper_while_held_at_end_of_turn() {
    let mut s = enchanted(&deck(BASH, DEF, 4), EnchantmentId::SlumberingEssence, 1);
    let c = find(&s, PileType::Hand, BASH);
    assert_eq!(local_cost(&s, c), 2);
    end_turns(&mut s, 1);
    assert_eq!(local_cost(&s, c), 1);
    end_turns(&mut s, 1);
    assert_eq!(local_cost(&s, c), 0);
    go(&mut s, BASH);
    assert_eq!(en(&s), 3);
    assert_eq!(local_cost(&s, c), 2, "the reduction lasts until played");
}

#[test]
fn slumbering_essence_only_counts_turns_spent_in_hand() {
    let mut s = enchanted(&deck(BASH, DEF, 4), EnchantmentId::SlumberingEssence, 1);
    let c = find(&s, PileType::Hand, BASH);
    go(&mut s, BASH);
    end_turns(&mut s, 1);
    assert_eq!(local_cost(&s, c), 2, "it was in the discard pile when the hand was flushed");
}

#[test]
fn souls_power_removes_exhaust() {
    let mut s = enchanted(&deck(CardId::Impervious, DEF, 4), EnchantmentId::SoulsPower, 1);
    let c = find(&s, PileType::Hand, CardId::Impervious);
    assert!(!card::has_keyword(&s.g, c, Keywords::EXHAUST));
    go(&mut s, CardId::Impervious);
    assert_eq!(s.g.card(c).pile, PileType::Discard);
    assert!(can_enchant(EnchantmentId::SoulsPower, CardId::Impervious));
    assert!(!can_enchant(EnchantmentId::SoulsPower, DEF), "only cards that exhaust");
}

#[test]
fn sown_gives_energy_once_per_combat() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Sown, 2);
    go(&mut s, STRIKE);
    assert_eq!(en(&s), 3 - 1 + 2);
    end_turns(&mut s, 1);
    go(&mut s, STRIKE);
    assert_eq!(en(&s), 3 - 1);
}

#[test]
fn spiral_replays_basic_strikes_and_defends() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Spiral, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12, "every time");
    assert!(can_enchant(EnchantmentId::Spiral, DEF));
    assert!(!can_enchant(EnchantmentId::Spiral, BASH), "Basic, but neither a Strike nor a Defend");
    assert!(!can_enchant(EnchantmentId::Spiral, CardId::Thunderclap));
}

#[test]
fn steady_retains() {
    let mut s = enchanted(&deck(STRIKE, DEF, 9), EnchantmentId::Steady, 1);
    let c = *s.g.combat().pcs[0].pile(PileType::Hand).iter().chain(s.g.combat().pcs[0].pile(PileType::Draw)).find(|c| s.g.card(**c).id == STRIKE).unwrap();
    assert!(card::has_keyword(&s.g, c, Keywords::RETAIN));
    // Make sure it is in hand, then end the turn.
    if s.g.card(c).pile != PileType::Hand {
        s.with_cx(|cx| CardPileCmd::add_to(cx, c, PileType::Hand).map(|_| ()));
    }
    end_turns(&mut s, 1);
    assert_eq!(s.g.card(c).pile, PileType::Hand);
}

#[test]
fn swift_draws_once_per_combat() {
    let mut s = enchanted(&deck(STRIKE, DEF, 7), EnchantmentId::Swift, 2);
    if s.g.card(find_any(&s, STRIKE)).pile != PileType::Hand {
        let c = find_any(&s, STRIKE);
        s.with_cx(|cx| CardPileCmd::add_to(cx, c, PileType::Hand).map(|_| ()));
    }
    let n = s.g.combat().pcs[0].hand.len();
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), n - 1 + 2);
    let c = find_any(&s, STRIKE);
    assert!(ench_of(&s, c).disabled);
    s.with_cx(|cx| CardPileCmd::add_to(cx, c, PileType::Hand).map(|_| ()));
    let n = s.g.combat().pcs[0].hand.len();
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), n - 1);
}

fn find_any(sim: &Sim, id: CardId) -> CardUid {
    ALL_PILES.iter().flat_map(|p| sim.g.combat().pcs[0].pile(*p).iter().copied()).find(|c| sim.g.card(*c).id == id).unwrap()
}

#[test]
fn tezcataras_ember_is_free_eternal_and_stronger() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::TezcatarasEmber, 1);
    let c = find(&s, PileType::Hand, STRIKE);
    assert!(card::has_keyword(&s.g, c, Keywords::ETERNAL));
    assert_eq!(s.g.card(c).cost.base, 0);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 9);
    assert_eq!(en(&s), 3);
    // A 2-cost card drops to 0 as well.
    let s = enchanted(&deck(BASH, DEF, 4), EnchantmentId::TezcatarasEmber, 1);
    assert_eq!(s.g.card(find(&s, PileType::Hand, BASH)).cost.base, 0);
}

#[test]
fn vigorous_boosts_the_first_play_only() {
    let mut s = enchanted(&deck(STRIKE, DEF, 4), EnchantmentId::Vigorous, 4);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 10);
    end_turns(&mut s, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    assert!(!can_enchant(EnchantmentId::Vigorous, DEF));
}

#[test]
fn enchantments_cannot_go_on_curses_or_statuses() {
    for e in [EnchantmentId::Clone, EnchantmentId::Steady, EnchantmentId::Sown, EnchantmentId::Swift, EnchantmentId::Adroit] {
        assert!(!can_enchant(e, CardId::Injury), "{e:?}");
        assert!(can_enchant(e, STRIKE), "{e:?}");
    }
}

// ------------------------------------------------------------------ afflictions

/// A fight with Strike, Defend x3 and Inflame in hand.
fn afflict_setup() -> Sim {
    let mut s = game("AFF", CharacterId::Ironclad, &[(STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0), (CardId::Inflame, 0)], &[]);
    fight(&mut s, &[DUMMY]);
    s
}

fn afflicted_history(sim: &Sim) -> Vec<(CardUid, AfflictionId)> {
    sim.g.history().iter().filter_map(|e| if let HistoryKind::CardAfflicted { card, affliction } = e.kind { Some((card, affliction)) } else { None }).collect()
}

#[test]
fn bound_marks_a_card_and_does_not_stack() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, STRIKE);
    assert!(afflict(&mut s, AfflictionId::Bound, c, 1));
    assert_eq!(affliction(&s, c), Some((AfflictionId::Bound, 1)));
    assert!(!afflict(&mut s, AfflictionId::Bound, c, 1), "not stackable");
    assert_eq!(affliction(&s, c), Some((AfflictionId::Bound, 1)));
    assert_eq!(afflicted_history(&s), vec![(c, AfflictionId::Bound)]);
    // Without the power that reads it, the card plays normally and keeps the affliction.
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
    assert_eq!(affliction(&s, c), Some((AfflictionId::Bound, 1)));
}

#[test]
fn entangled_marks_a_card_and_blocks_other_afflictions() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, STRIKE);
    assert!(afflict(&mut s, AfflictionId::Entangled, c, 1));
    assert!(!afflict(&mut s, AfflictionId::Ringing, c, 1), "a card carries one affliction");
    assert_eq!(affliction(&s, c), Some((AfflictionId::Entangled, 1)));
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

#[test]
fn galvanized_stacks() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, CardId::Inflame);
    assert!(afflict(&mut s, AfflictionId::Galvanized, c, 2));
    assert!(afflict(&mut s, AfflictionId::Galvanized, c, 3));
    assert_eq!(affliction(&s, c), Some((AfflictionId::Galvanized, 5)));
    assert_eq!(afflicted_history(&s).len(), 2);
    go(&mut s, CardId::Inflame);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2, "the card itself is unchanged");
}

#[test]
fn hexed_clears_itself_when_the_card_enters_combat_without_hex() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, STRIKE);
    assert!(afflict(&mut s, AfflictionId::Hexed, c, 1));
    // A copy of a hexed card entering combat while the player is not hexed loses the affliction...
    let copy = s.with_cx(|cx| {
        let copy = card::create_clone(cx.g, c);
        CardPileCmd::add_generated_card_to_combat(cx, copy, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(copy)
    });
    assert_eq!(affliction(&s, copy), None);
    assert_eq!(affliction(&s, c), Some((AfflictionId::Hexed, 1)), "only the entering card is checked");
    // ...and keeps it while HexPower is present.
    apply_power(&mut s, P, PowerId::HexPower, 1);
    assert!(s.g.has_power(P, PowerId::HexPower));
    let d = find(&s, PileType::Hand, DEF);
    if affliction(&s, d).is_none() {
        assert!(afflict(&mut s, AfflictionId::Hexed, d, 1));
    }
    let copy = s.with_cx(|cx| {
        let copy = card::create_clone(cx.g, d);
        CardPileCmd::add_generated_card_to_combat(cx, copy, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(copy)
    });
    assert_eq!(affliction(&s, copy).map(|a| a.0), Some(AfflictionId::Hexed));
}

#[test]
fn ringing_marks_a_card() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, DEF);
    assert!(afflict(&mut s, AfflictionId::Ringing, c, 1));
    assert!(!afflict(&mut s, AfflictionId::Ringing, c, 1), "not stackable");
    assert_eq!(affliction(&s, c), Some((AfflictionId::Ringing, 1)));
    play(&mut s, DEF, None);
    assert_eq!(block(&s, P), 5);
}

#[test]
fn smog_marks_a_card_and_can_be_cleared() {
    let mut s = afflict_setup();
    let c = find(&s, PileType::Hand, DEF);
    assert!(afflict(&mut s, AfflictionId::Smog, c, 1));
    assert_eq!(affliction(&s, c), Some((AfflictionId::Smog, 1)));
    CardCmd::clear_affliction(&mut s.g, c);
    assert_eq!(affliction(&s, c), None);
    assert!(afflict(&mut s, AfflictionId::Smog, c, 1), "and applied again");
}

#[test]
fn tainted_only_afflicts_skills_and_stacks() {
    let mut s = afflict_setup();
    let (strike, def, inflame) = (find(&s, PileType::Hand, STRIKE), find(&s, PileType::Hand, DEF), find(&s, PileType::Hand, CardId::Inflame));
    assert!(!afflict(&mut s, AfflictionId::Tainted, strike, 1));
    assert!(!afflict(&mut s, AfflictionId::Tainted, inflame, 1));
    assert!(afflict(&mut s, AfflictionId::Tainted, def, 1));
    assert!(afflict(&mut s, AfflictionId::Tainted, def, 2));
    assert_eq!(affliction(&s, def), Some((AfflictionId::Tainted, 3)));
    assert_eq!(affliction(&s, strike), None);
}

// ------------------------------------------------------------------ powers

#[test]
fn clarity_power_draws_an_extra_card_for_three_turns() {
    let mut s = with_potion(PotionId::Clarity, &of(DEF, 20));
    drink(&mut s);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6, "the potion draws one card");
    assert_eq!(power(&s, P, PowerId::ClarityPower), 3);
    let mut hands = Vec::new();
    let mut amounts = Vec::new();
    for _ in 0..4 {
        end_turns(&mut s, 1);
        hands.push(s.g.combat().pcs[0].hand.len());
        amounts.push(power(&s, P, PowerId::ClarityPower));
    }
    // The hand is drawn before `AfterSideTurnStart` ticks the power down.
    assert_eq!(hands, vec![6, 6, 6, 5]);
    assert_eq!(amounts, vec![2, 1, 0, 0]);
}

#[test]
fn demise_power_hurts_its_owner_every_turn_end() {
    let mut s = with_potion(PotionId::PowderedDemise, &of(DEF, 5));
    let e = e0(&s);
    throw(&mut s);
    assert_eq!(power(&s, e, PowerId::DemisePower), 9);
    s.with_cx(|cx| CreatureCmd::gain_block(cx, e, Dec::from_i32(50), ValueProp::UNPOWERED, None).map(|_| ()));
    assert_eq!(dealt(&mut s, |s| end_turns(s, 1)), 9, "unblockable");
    assert_eq!(dealt(&mut s, |s| end_turns(s, 1)), 9, "it does not tick down");
    assert_eq!(power(&s, e, PowerId::DemisePower), 9);
    assert_eq!(player_hp(&s), 80, "only at the end of its owner's side's turn");
}

#[test]
fn duplication_power_replays_the_next_card() {
    let mut s = with_potion(PotionId::Duplicator, &deck(STRIKE, STRIKE, 4));
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::DuplicationPower), 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 12);
    assert_eq!(en(&s), 2, "paid once");
    assert_eq!(power(&s, P, PowerId::DuplicationPower), 0);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

#[test]
fn duplication_power_expires_at_end_of_turn() {
    let mut s = with_potion(PotionId::Duplicator, &of(STRIKE, 5));
    drink(&mut s);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DuplicationPower), 0);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

#[test]
fn gigantification_triples_the_next_attack() {
    let mut s = with_potion(PotionId::GigantificationPotion, &[(STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::GigantificationPower), 1);
    go(&mut s, DEF);
    assert_eq!(power(&s, P, PowerId::GigantificationPower), 1, "skills do not use it up");
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 18);
    assert_eq!(power(&s, P, PowerId::GigantificationPower), 0);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

#[test]
fn gigantification_with_weak_and_potions() {
    let mut s = with_potions(&[PotionId::GigantificationPotion, PotionId::FirePotion], &of(STRIKE, 5), &[DUMMY]);
    drink(&mut s);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    let e = e0(&s);
    // Unpowered potion damage is not an attack: no multiplier, no consumption.
    assert_eq!(dealt(&mut s, |s| s.step(Action::UsePotion { slot: 1, target: Some(e) })), 20);
    assert_eq!(power(&s, P, PowerId::GigantificationPower), 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 13, "6 * 3 * 0.75 = 13.5");
}

#[test]
fn gigantification_stacks_cover_one_attack_each() {
    let mut s = with_potions(&[PotionId::GigantificationPotion, PotionId::GigantificationPotion], &of(STRIKE, 5), &[DUMMY]);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    s.step(Action::UsePotion { slot: 1, target: Some(P) });
    assert_eq!(power(&s, P, PowerId::GigantificationPower), 2);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 18);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 18);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 6);
}

#[test]
fn radiance_power_gives_energy_for_three_turns() {
    let mut s = with_potion(PotionId::RadiantTincture, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(en(&s), 4);
    assert_eq!(power(&s, P, PowerId::RadiancePower), 3);
    let mut energies = Vec::new();
    for _ in 0..4 {
        end_turns(&mut s, 1);
        energies.push(en(&s));
    }
    assert_eq!(energies, vec![4, 4, 4, 3]);
    assert_eq!(power(&s, P, PowerId::RadiancePower), 0);
}

#[test]
fn regen_power_heals_and_ticks_down() {
    let mut s = with_potion(PotionId::RegenPotion, &of(DEF, 5));
    s.g.creatures[0].hp = 50;
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::RegenPower), 5);
    end_turns(&mut s, 1);
    assert_eq!((player_hp(&s), power(&s, P, PowerId::RegenPower)), (55, 4));
    end_turns(&mut s, 1);
    assert_eq!((player_hp(&s), power(&s, P, PowerId::RegenPower)), (59, 3));
    end_turns(&mut s, 3);
    assert_eq!((player_hp(&s), power(&s, P, PowerId::RegenPower)), (65, 0));
}

#[test]
fn tainted_power_adds_damage_taken_until_the_enemy_turn_ends() {
    let mut s = with_potion(PotionId::FirePotion, &of(STRIKE, 5));
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::TaintedPower, 3);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 9);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 13, "(6 + 3) * 1.5 = 13.5");
    assert_eq!(dealt(&mut s, throw), 20, "unpowered damage is not increased");
    end_turns(&mut s, 1);
    assert_eq!(power(&s, e, PowerId::TaintedPower), 0, "removed when the enemy turn ends");
}

#[test]
fn tainted_power_on_the_player_lasts_through_the_enemy_turn() {
    let mut s = game("TAINT", CharacterId::Ironclad, &of(DEF, 5), &[]);
    fight(&mut s, &[MonsterId::SingleAttackMoveMonster]);
    apply_power(&mut s, P, PowerId::TaintedPower, 3);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 80 - (1 + 3));
    assert_eq!(power(&s, P, PowerId::TaintedPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 80 - (1 + 3) - 1);
}

// ------------------------------------------------------------------ potions: powers on a target

macro_rules! self_power_potion {
    ($name:ident, $potion:ident, $power:ident, $amount:expr) => {
        #[test]
        fn $name() {
            let mut s = with_potion(PotionId::$potion, &of(DEF, 5));
            drink(&mut s);
            assert_eq!(power(&s, P, PowerId::$power), $amount);
        }
    };
}

macro_rules! enemy_power_potion {
    ($name:ident, $potion:ident, $power:ident, $amount:expr) => {
        #[test]
        fn $name() {
            let mut s = with_potion(PotionId::$potion, &of(DEF, 5));
            let e = e0(&s);
            throw(&mut s);
            assert_eq!(power(&s, e, PowerId::$power), $amount);
            assert_eq!(s.g.power(s.g.get_power(e, PowerId::$power).unwrap()).applier, Some(P));
        }
    };
}

self_power_potion!(dexterity_potion_gives_two_dexterity, DexterityPotion, DexterityPower, 2);
self_power_potion!(strength_potion_gives_two_strength, StrengthPotion, StrengthPower, 2);
self_power_potion!(mazaleths_gift_gives_one_ritual, MazalethsGift, RitualPower, 1);
self_power_potion!(lucky_tonic_gives_one_buffer, LuckyTonic, BufferPower, 1);
self_power_potion!(regen_potion_gives_five_regen, RegenPotion, RegenPower, 5);
self_power_potion!(gigantification_potion_gives_one_stack, GigantificationPotion, GigantificationPower, 1);
self_power_potion!(heart_of_iron_gives_seven_plating, HeartOfIron, PlatingPower, 7);
self_power_potion!(liquid_bronze_gives_three_thorns, LiquidBronze, ThornsPower, 3);
self_power_potion!(stable_serum_retains_the_hand_for_two_turns, StableSerum, RetainHandPower, 2);
self_power_potion!(duplicator_gives_one_duplication, Duplicator, DuplicationPower, 1);
enemy_power_potion!(beetle_juice_shrinks_for_four_turns, BeetleJuice, ShrinkPower, 4);
enemy_power_potion!(powdered_demise_applies_nine_demise, PowderedDemise, DemisePower, 9);
enemy_power_potion!(vulnerable_potion_applies_three, VulnerablePotion, VulnerablePower, 3);
enemy_power_potion!(weak_potion_applies_three, WeakPotion, WeakPower, 3);

#[test]
fn fysh_oil_gives_strength_and_dexterity() {
    let mut s = with_potion(PotionId::FyshOil, &of(DEF, 5));
    drink(&mut s);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (1, 1));
}

#[test]
fn flex_potion_gives_five_strength_this_turn() {
    let mut s = with_potion(PotionId::FlexPotion, &of(STRIKE, 5));
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 5);
    assert_eq!(dealt(&mut s, |s| go(s, STRIKE)), 11);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
}

#[test]
fn speed_potion_gives_five_dexterity_this_turn() {
    let mut s = with_potion(PotionId::SpeedPotion, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 5);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::DexterityPower), 0);
}

#[test]
fn shackling_potion_saps_seven_strength_from_every_enemy_this_turn() {
    let mut s = with_potions(&[PotionId::ShacklingPotion], &of(DEF, 5), &[DUMMY, DUMMY]);
    splash(&mut s);
    for i in 0..2 {
        let e = enemy(&s, i);
        assert_eq!(power(&s, e, PowerId::ShacklingPotionPower), 7);
        assert_eq!(power(&s, e, PowerId::StrengthPower), -7);
    }
    end_turns(&mut s, 1);
    assert_eq!(power(&s, enemy(&s, 0), PowerId::StrengthPower), 0);
}

#[test]
fn potion_of_binding_weakens_and_exposes_every_enemy() {
    let mut s = with_potions(&[PotionId::PotionOfBinding], &of(DEF, 5), &[DUMMY, DUMMY]);
    splash(&mut s);
    for i in 0..2 {
        let e = enemy(&s, i);
        assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (1, 1));
    }
}

// ------------------------------------------------------------------ potions: block, damage, resources

#[test]
fn block_potion_gives_twelve_unpowered_block() {
    let mut s = with_potion(PotionId::BlockPotion, &of(DEF, 5));
    apply_power(&mut s, P, PowerId::DexterityPower, 3);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    drink(&mut s);
    assert_eq!(block(&s, P), 12);
}

#[test]
fn ship_in_a_bottle_blocks_now_and_next_turn() {
    let mut s = with_potion(PotionId::ShipInABottle, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(block(&s, P), 10);
    assert_eq!(power(&s, P, PowerId::BlockNextTurnPower), 10);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 10);
    assert_eq!(power(&s, P, PowerId::BlockNextTurnPower), 0);
}

#[test]
fn fortifier_triples_current_block() {
    let mut s = with_potion(PotionId::Fortifier, &of(DEF, 5));
    go(&mut s, DEF);
    drink(&mut s);
    assert_eq!(block(&s, P), 15, "5 + 2 * 5");
    let mut s = with_potion(PotionId::Fortifier, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn fire_potion_deals_twenty_unpowered() {
    let mut s = with_potion(PotionId::FirePotion, &of(DEF, 5));
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(dealt(&mut s, throw), 20);
}

#[test]
fn potion_shaped_rock_deals_fifteen() {
    let mut s = with_potion(PotionId::PotionShapedRock, &of(DEF, 5));
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    assert_eq!(dealt(&mut s, throw), 15);
}

#[test]
fn explosive_ampoule_hits_every_enemy_for_ten() {
    let mut s = with_potions(&[PotionId::ExplosiveAmpoule], &of(DEF, 5), &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    splash(&mut s);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (10, 10));
    assert_eq!(player_hp(&s), 80);
}

#[test]
fn foul_potion_hits_everyone_in_combat() {
    let mut s = with_potions(&[PotionId::FoulPotion], &of(DEF, 5), &[DUMMY, DUMMY]);
    assert_eq!(potion_b(PotionId::FoulPotion).target_type(&s.g, PotionId::FoulPotion), TargetType::AllEnemies);
    assert!(s.legal_actions().contains(&Action::UsePotion { slot: 0, target: None }));
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    go(&mut s, DEF);
    splash(&mut s);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (12, 12));
    assert_eq!((player_hp(&s), block(&s, P)), (80 - 7, 0), "the thrower is hit too (12 - 5 block)");
}

#[test]
fn foul_potion_outside_combat() {
    let mut s = Sim::new_run("FOUL", CharacterId::Ironclad, 0);
    let b = potion_b(PotionId::FoulPotion);
    assert_eq!(b.target_type(&s.g, PotionId::FoulPotion), TargetType::TargetedNoCreature);
    // Not usable in an ordinary room (the run starts in Neow's event).
    assert!(!b.passes_custom_usability_check(&s.g, PotionRef(0)));
    // In a merchant's room it is thrown at the merchant for 100 gold.
    s.g.run_mut().room_type = RoomType::Shop;
    s.g.run_mut().event = None;
    assert!(b.passes_custom_usability_check(&s.g, PotionRef(0)));
    let gold = s.g.players[0].gold;
    s.with_cx(|cx| b.on_use(cx, PotionRef(0), PotionId::FoulPotion, None));
    assert_eq!(s.g.players[0].gold, gold + 100);
    // Anywhere else nothing happens.
    s.g.run_mut().room_type = RoomType::RestSite;
    assert!(!b.passes_custom_usability_check(&s.g, PotionRef(0)));
    s.with_cx(|cx| b.on_use(cx, PotionRef(0), PotionId::FoulPotion, None));
    assert_eq!(s.g.players[0].gold, gold + 100);
}

#[test]
fn energy_potion_gives_two_energy() {
    let mut s = with_potion(PotionId::EnergyPotion, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(en(&s), 5);
}

#[test]
fn radiant_tincture_gives_energy_and_radiance() {
    let mut s = with_potion(PotionId::RadiantTincture, &of(DEF, 5));
    drink(&mut s);
    assert_eq!((en(&s), power(&s, P, PowerId::RadiancePower)), (4, 3));
}

#[test]
fn fruit_juice_raises_max_hp_by_five() {
    let mut s = with_potion(PotionId::FruitJuice, &of(DEF, 5));
    s.g.creatures[0].hp = 40;
    drink(&mut s);
    assert_eq!((s.g.creature(P).max_hp, player_hp(&s)), (85, 45));
}

#[test]
fn fairy_in_a_bottle_revives_at_thirty_percent() {
    let mut s = with_potions(&[PotionId::FairyInABottle], &of(DEF, 5), &[MonsterId::SingleAttackMoveMonster]);
    assert!(!s.legal_actions().iter().any(|a| matches!(a, Action::UsePotion { .. })), "automatic potions cannot be used by hand");
    s.g.creatures[0].hp = 1;
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 24, "80 * 0.3");
    assert!(s.g.players[0].potions[0].is_none());
    assert!(s.in_combat() && !s.g.lost);
    assert!(s.g.history().iter().any(|e| matches!(e.kind, HistoryKind::PotionUsed { potion: PotionId::FairyInABottle, target: Some(P) })));
    // No second fairy: the next lethal hit kills.
    s.g.creatures[0].hp = 1;
    end_turns(&mut s, 1);
    assert!(s.g.lost);
}

#[test]
fn fairy_in_a_bottle_heals_at_least_one() {
    sts2::init();
    let mut spec = SandboxSpec::new("POT", CharacterId::Ironclad);
    spec.deck = Some(of(DEF, 5));
    spec.relics = Some(Vec::new());
    spec.potions = vec![PotionId::FairyInABottle];
    spec.max_hp = Some(3);
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, &[MonsterId::SingleAttackMoveMonster]);
    s.g.creatures[0].hp = 1;
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 1, "max(3 * 0.3, 1) = 1");
    assert!(!s.g.lost);
}

// ------------------------------------------------------------------ potions: cards

#[test]
fn cure_all_gives_energy_and_cards() {
    let mut s = with_potion(PotionId::CureAll, &of(DEF, 8));
    drink(&mut s);
    assert_eq!((en(&s), s.g.combat().pcs[0].hand.len()), (4, 7));
}

#[test]
fn swift_potion_draws_three() {
    let mut s = with_potion(PotionId::SwiftPotion, &of(DEF, 9));
    drink(&mut s);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 8);
}

#[test]
fn clarity_draws_one_and_applies_three_clarity() {
    let mut s = with_potion(PotionId::Clarity, &of(DEF, 9));
    drink(&mut s);
    assert_eq!((s.g.combat().pcs[0].hand.len(), power(&s, P, PowerId::ClarityPower)), (6, 3));
}

#[test]
fn blessing_of_the_forge_upgrades_the_hand() {
    let mut s = with_potion(PotionId::BlessingOfTheForge, &[(STRIKE, 0), (STRIKE, 1), (DEF, 0), (BASH, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    drink(&mut s);
    assert!(s.g.combat().pcs[0].hand.iter().all(|c| s.g.card(*c).upgrade == 1));
    assert!(s.g.combat().pcs[0].draw.iter().all(|c| s.g.card(*c).upgrade == 0 || s.g.card(*c).id == STRIKE));
    let upgraded: usize = ALL_PILES.iter().flat_map(|p| s.g.combat().pcs[0].pile(*p).iter()).filter(|c| s.g.card(**c).upgrade == 1).count();
    assert!((5..=6).contains(&upgraded), "five hand cards, plus the pre-upgraded Strike if it was not drawn");
}

#[test]
fn bottled_potential_reshuffles_the_hand_and_draws_five() {
    let mut s = with_potion(PotionId::BottledPotential, &[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, STRIKE);
    let shuffles = |s: &mut Sim| s.drain_events().iter().filter(|e| matches!(e, LogEvent::Shuffled)).count();
    shuffles(&mut s);
    drink(&mut s);
    assert_eq!(shuffles(&mut s), 1);
    // 4 hand cards + 3 draw + 1 discard are all shuffled into the draw pile, then 5 are drawn.
    let c = s.g.combat();
    assert_eq!((c.pcs[0].hand.len(), c.pcs[0].draw.len(), c.pcs[0].discard.len()), (5, 3, 0));
}

#[test]
fn distilled_chaos_plays_the_top_three_cards() {
    let mut s = with_potion(PotionId::DistilledChaos, &of(STRIKE, 8));
    assert_eq!(dealt(&mut s, drink), 18);
    let c = s.g.combat();
    assert_eq!((c.pcs[0].energy, c.pcs[0].hand.len(), c.pcs[0].draw.len(), c.pcs[0].discard.len()), (3, 5, 0, 3));
}

#[test]
fn glowwater_exhausts_the_hand_and_draws_ten() {
    let mut s = with_potion(PotionId::GlowwaterPotion, &of(DEF, 12));
    drink(&mut s);
    let c = s.g.combat();
    assert_eq!((c.pcs[0].exhaust.len(), c.pcs[0].hand.len(), c.pcs[0].draw.len()), (5, 7, 0));
    let mut s = with_potion(PotionId::GlowwaterPotion, &of(DEF, 20));
    drink(&mut s);
    assert_eq!((s.g.combat().pcs[0].exhaust.len(), s.g.combat().pcs[0].hand.len()), (5, 10));
}

fn choose_a_card_potion(potion: PotionId, check: impl Fn(&CardDef) -> bool) {
    let mut s = with_potion(potion, &of(DEF, 5));
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::ChooseACard));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.cards.len(), req.can_skip), (3, true));
    let ids: Vec<CardId> = req.cards.iter().map(|c| s.g.card(*c).id).collect();
    assert!(ids.iter().all(|c| check(c.def())), "{ids:?}");
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2], "distinct: {ids:?}");
    let pick = req.cards[1];
    s.step(Action::Select { idx: 1 });
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    assert_eq!(s.g.card(pick).pile, PileType::Hand);
    assert_eq!(s.g.card(pick).id, ids[1]);
    assert_eq!(card::cost(&s.g, pick), 0, "free this turn");
    assert!(s.g.players[0].potions[0].is_none());
    // Skipping adds nothing (the potion is still spent).
    let mut s = with_potion(potion, &of(DEF, 5));
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    s.step(Action::Skip);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    assert!(s.g.players[0].potions[0].is_none());
}

#[test]
fn attack_potion_offers_three_attacks() {
    choose_a_card_potion(PotionId::AttackPotion, |d| d.ty == CardType::Attack && d.pool == Some(CardPoolId::IroncladCardPool));
}

#[test]
fn skill_potion_offers_three_skills() {
    choose_a_card_potion(PotionId::SkillPotion, |d| d.ty == CardType::Skill && d.pool == Some(CardPoolId::IroncladCardPool));
}

#[test]
fn power_potion_offers_three_powers() {
    choose_a_card_potion(PotionId::PowerPotion, |d| d.ty == CardType::Power && d.pool == Some(CardPoolId::IroncladCardPool));
}

#[test]
fn colorless_potion_offers_three_colorless_cards() {
    choose_a_card_potion(PotionId::ColorlessPotion, |d| d.pool == Some(CardPoolId::ColorlessCardPool));
}

#[test]
fn orobic_acid_adds_a_free_attack_skill_and_power() {
    let mut s = with_potion(PotionId::OrobicAcid, &of(DEF, 5));
    drink(&mut s);
    let hand = s.g.combat().pcs[0].hand.clone();
    assert_eq!(hand.len(), 8);
    let types: Vec<CardType> = hand[5..].iter().map(|c| s.g.card(*c).ty()).collect();
    assert_eq!(types, vec![CardType::Attack, CardType::Skill, CardType::Power]);
    for c in &hand[5..] {
        assert_eq!(card::cost(&s.g, *c), 0);
        assert_eq!(s.g.card(*c).def().pool, Some(CardPoolId::IroncladCardPool));
    }
    // The cost comes back next turn for a card that is still around.
    let kept = hand[5];
    let base = s.g.card(kept).cost.base;
    s.with_cx(|cx| {
        cx.card_mut(kept).single_turn_retain = true;
        Ok(())
    });
    end_turns(&mut s, 1);
    if s.g.card(kept).pile == PileType::Hand && base > 0 {
        assert_eq!(local_cost(&s, kept), base);
    }
}

#[test]
fn droplet_of_precognition_fetches_a_card_from_the_draw_pile() {
    let mut s = with_potion(PotionId::DropletOfPrecognition, &[(DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0), (BASH, 0), (STRIKE, 0)]);
    // Make the draw pile known: Bash and Strike plus two Defends.
    s.with_cx(|cx| {
        for id in [BASH, STRIKE] {
            let c = ALL_PILES.iter().flat_map(|p| cx.combat().pcs[0].pile(*p).iter().copied()).find(|c| cx.card(*c).id == id).unwrap();
            if cx.card(c).pile == PileType::Hand {
                let swap = cx.combat().pcs[0].draw.iter().copied().find(|d| cx.card(*d).id == DEF).unwrap();
                CardPileCmd::add_to(cx, c, PileType::Draw)?;
                CardPileCmd::add_to(cx, swap, PileType::Hand)?;
            }
        }
        Ok(())
    });
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::CombatPile));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.cards.len(), req.min, req.max, req.pile), (4, 1, 1, PileType::Draw));
    pick_card(&mut s, BASH);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    assert_eq!(s.g.card(find(&s, PileType::Hand, BASH)).cost.has_local_modifiers(), false, "not made free");
    assert_eq!(s.g.combat().pcs[0].draw.len(), 3);
}

#[test]
fn liquid_memories_returns_a_discarded_card_for_free() {
    let mut s = with_potion(PotionId::LiquidMemories, &[(BASH, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, BASH);
    go(&mut s, STRIKE);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::CombatPile));
    assert_eq!(s.pending_choice().unwrap().0.pile, PileType::Discard);
    pick_card(&mut s, BASH);
    let c = find(&s, PileType::Hand, BASH);
    assert_eq!(card::cost(&s.g, c), 0);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![STRIKE]);
    go(&mut s, BASH);
    assert_eq!(en(&s), 0, "3 - 2 - 1 - 0");
    // A single discarded card is taken without asking; an empty discard pile does nothing.
    let mut s = with_potion(PotionId::LiquidMemories, &[(BASH, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    go(&mut s, BASH);
    drink(&mut s);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(card::cost(&s.g, find(&s, PileType::Hand, BASH)), 0);
    let mut s = with_potion(PotionId::LiquidMemories, &of(DEF, 5));
    drink(&mut s);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
}

#[test]
fn gamblers_brew_discards_any_number_and_redraws() {
    let mut s = with_potion(PotionId::GamblersBrew, &[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::HandForDiscard));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max, req.cards.len()), (0, 5, 5));
    assert!(matches!(req.source, Some(ModelRef::Potion(_))), "the potion is the selection source");
    s.step(Action::Select { idx: 0 });
    s.step(Action::Select { idx: 1 });
    s.step(Action::Select { idx: 2 });
    s.step(Action::Confirm);
    let c = s.g.combat();
    assert_eq!((c.pcs[0].hand.len(), c.pcs[0].discard.len(), c.pcs[0].draw.len()), (5, 3, 0));
    // Choosing nothing draws nothing.
    let mut s = with_potion(PotionId::GamblersBrew, &of(DEF, 8));
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    s.step(Action::Confirm);
    assert_eq!((s.g.combat().pcs[0].hand.len(), s.g.combat().pcs[0].discard.len()), (5, 0));
}

#[test]
fn touch_of_insanity_makes_a_card_free_for_the_combat() {
    let mut s = with_potion(PotionId::TouchOfInsanity, &[(BASH, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)]);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
    assert_eq!(s.pending_choice().unwrap().0.cards.len(), 5);
    pick_card(&mut s, BASH);
    let c = find(&s, PileType::Hand, BASH);
    assert_eq!(card::cost(&s.g, c), 0);
    go(&mut s, BASH);
    assert_eq!(en(&s), 3);
    end_turns(&mut s, 1);
    assert_eq!(card::cost(&s.g, c), 0, "for the whole combat");
}

#[test]
fn touch_of_insanity_only_offers_cards_that_cost_something() {
    // Offering costs 0: with one costly card the choice is skipped and that card is taken.
    let mut s = with_potion(PotionId::TouchOfInsanity, &[(BASH, 0), (CardId::Offering, 0), (CardId::Offering, 0), (CardId::Offering, 0), (CardId::Offering, 0)]);
    drink(&mut s);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(card::cost(&s.g, find(&s, PileType::Hand, BASH)), 0);
}

#[test]
fn snecko_oil_draws_seven_and_randomizes_costs() {
    let mut s = with_potion(PotionId::SneckoOil, &[(BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (CardId::Whirlwind, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0), (BASH, 0)]);
    let mut rng = s.g.rng(Stream::CombatEnergyCosts).clone();
    drink(&mut s);
    let hand = s.g.combat().pcs[0].hand.clone();
    assert_eq!(hand.len(), 10, "5 + 7, capped by the hand size");
    let mut seen = Vec::new();
    for c in hand {
        if s.g.card(c).cost.costs_x {
            assert!(!s.g.card(c).cost.has_local_modifiers(), "X-cost cards are skipped");
            continue;
        }
        let expected = rng.next_int(4);
        assert_eq!(local_cost(&s, c), expected);
        seen.push(expected);
    }
    assert!(seen.iter().all(|c| (0..4).contains(c)));
    assert!(seen.iter().any(|c| *c != 2), "costs actually changed: {seen:?}");
    assert_eq!(s.g.rng(Stream::CombatEnergyCosts).clone().next_int(4), rng.next_int(4), "one roll per card");
    // The new costs last this turn (or until played).
    let kept = s.g.combat().pcs[0].hand.iter().copied().find(|c| !s.g.card(*c).cost.costs_x).unwrap();
    s.with_cx(|cx| {
        cx.card_mut(kept).single_turn_retain = true;
        Ok(())
    });
    end_turns(&mut s, 1);
    assert_eq!(local_cost(&s, kept), 2);
}

#[test]
fn entropic_brew_fills_every_empty_slot() {
    let run = || {
        let mut s = with_potion(PotionId::EntropicBrew, &of(DEF, 5));
        let slots = s.g.players[0].potions.len();
        assert!(slots >= 2);
        s.step(Action::UsePotion { slot: 0, target: Some(P) });
        let got: Vec<PotionId> = s.g.players[0].potions.iter().map(|p| p.as_ref().expect("slot filled").id).collect();
        assert_eq!(got.len(), slots);
        got
    };
    let a = run();
    assert_eq!(a, run(), "deterministic for a seed");
    for p in &a {
        let pool = p.def().pool;
        assert!(pool == Some(PotionPoolId::SharedPotionPool) || pool == Some(PotionPoolId::IroncladPotionPool), "{p:?}");
    }
}

#[test]
fn entropic_brew_keeps_other_potions() {
    let mut s = with_potions(&[PotionId::FirePotion, PotionId::EntropicBrew], &of(DEF, 5), &[DUMMY]);
    s.step(Action::UsePotion { slot: 1, target: Some(P) });
    assert_eq!(s.g.players[0].potions[0].as_ref().unwrap().id, PotionId::FirePotion);
    assert!(s.g.players[0].potions.iter().all(|p| p.is_some()));
}
