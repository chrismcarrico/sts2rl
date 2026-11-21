//! Co-op multiplayer content pass, last files: the multiplayer-only powers (Tank/Guarded,
//! Covered/Intercept, Flanking, Knockdown, Sneaky, HammerTime, BeaconOfHope) and a sample of the
//! restored owner filters of player hooks and card-owner filters (Entropy, Demesne, Tyranny,
//! WasteAway, Panache, Automation, SentryMode, StarNextTurn, VitruvianMinion). Two players throughout.

use sts2::core::prelude::{CreatureCmd, Dec, ForgeCmd, PowerCmd, ValueProp};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn spec(seed: &str, c: CharacterId, deck: &[(CardId, u8)]) -> SandboxSpec {
    let mut s = SandboxSpec::new(seed, c);
    if !deck.is_empty() {
        s.deck = Some(deck.to_vec());
    }
    s.relics = Some(Vec::new());
    s
}

fn coop_with(seed: &str, chars: [CharacterId; 2], decks: [&[(CardId, u8)]; 2]) -> Sim {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[spec(seed, chars[0], decks[0]), spec(seed, chars[1], decks[1])]);
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
    sim
}

fn coop(seed: &str) -> Sim {
    coop_with(seed, [CharacterId::Ironclad, CharacterId::Silent], [&[], &[]])
}

fn apply(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32, applier: Option<CreatureId>) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), applier, None).map(|_| ()));
}

fn amount(sim: &Sim, c: CreatureId, id: PowerId) -> Option<i32> {
    sim.g.get_power(c, id).map(|p| sim.g.power(p).amount)
}

fn enemy(sim: &Sim) -> CreatureId {
    sim.g.combat().enemies[0]
}

/// HP lost by `target` to a powered attack of `amount` from `dealer` (block cleared first).
fn hit(sim: &mut Sim, target: CreatureId, dealer: CreatureId, amount: i32) -> i32 {
    sim.g.creature_mut(target).block = 0;
    let hp = sim.g.creature(target).hp;
    sim.with_cx(|cx| CreatureCmd::damage(cx, &[target], Dec::from_i32(amount), ValueProp::MOVE, Some(dealer), None).map(|_| ()));
    hp - sim.g.creature(target).hp
}

fn end_round(sim: &mut Sim) {
    for p in [P0, P1] {
        if sim.acting_players().contains(&p) {
            sim.step_as(p, Action::EndTurn);
        }
    }
}

/// Answers every pending choice with the first option (then confirms); returns who answered.
fn answer_all(sim: &mut Sim) -> Vec<PlayerId> {
    let mut who = Vec::new();
    while let Some((p, picked)) = sim.pending_choice().map(|(req, partial)| (req.player, !partial.is_empty())) {
        who.push(p);
        let legal = sim.legal_actions_for(p).to_vec();
        let confirm = legal.iter().copied().find(|a| matches!(a, Action::Confirm));
        let a = (if picked { confirm } else { None })
            .or_else(|| legal.iter().copied().find(|a| matches!(a, Action::Select { .. })))
            .or(confirm)
            .expect("an answer");
        sim.step_as(p, a);
    }
    who
}

/// Plays the first card with id `id` in `p`'s hand (at the enemy if it targets).
fn play(sim: &mut Sim, p: PlayerId, id: CardId) {
    let a = sim
        .legal_actions_for(p)
        .to_vec()
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand, .. } if sim.g.card(sim.g.pc(p).hand[*hand as usize]).id == id))
        .unwrap_or_else(|| panic!("{p:?} can play {id:?}"));
    sim.step_as(p, a);
}

fn count_in(sim: &Sim, p: PlayerId, id: CardId) -> usize {
    sim.g.combat_cards_of(p).into_iter().filter(|c| sim.g.card(*c).id == id).count()
}

// ------------------------------------------------------------------ multiplayer-only powers

#[test]
fn tank_doubles_hits_on_itself_and_guards_the_teammate() {
    let mut sim = coop("MPF1");
    let e = enemy(&sim);
    apply(&mut sim, P0.creature(), PowerId::TankPower, 1, Some(P0.creature()));
    assert_eq!(amount(&sim, P1.creature(), PowerId::GuardedPower), Some(1), "the teammate is guarded");
    assert_eq!(sim.g.power(sim.g.get_power(P1.creature(), PowerId::GuardedPower).unwrap()).applier, Some(P0.creature()));
    assert!(!sim.g.has_power(P0.creature(), PowerId::GuardedPower), "not the tank itself");
    assert_eq!(hit(&mut sim, P0.creature(), e, 6), 12, "the tank takes double");
    assert_eq!(hit(&mut sim, P1.creature(), e, 6), 3, "the guarded teammate takes half");
    // Guarded goes when its applier dies.
    sim.with_cx(|cx| CreatureCmd::kill(cx, P0.creature(), true));
    assert!(!sim.g.has_power(P1.creature(), PowerId::GuardedPower));
}

#[test]
fn covered_moves_hits_onto_the_interceptor() {
    let mut sim = coop("MPF2");
    let e = enemy(&sim);
    apply(&mut sim, P1.creature(), PowerId::CoveredPower, 1, Some(P0.creature()));
    assert!(sim.g.has_power(P0.creature(), PowerId::InterceptPower), "the applier intercepts");
    assert_eq!(hit(&mut sim, P1.creature(), e, 6), 0, "the covered player takes nothing");
    assert_eq!(hit(&mut sim, P0.creature(), e, 6), 12, "the interceptor takes (covered + 1) x");
    // Both end after the enemy turn.
    end_round(&mut sim);
    assert!(!sim.g.has_power(P1.creature(), PowerId::CoveredPower));
    assert!(!sim.g.has_power(P0.creature(), PowerId::InterceptPower));
}

#[test]
fn flanking_and_knockdown_boost_everyone_but_the_applier() {
    for id in [PowerId::FlankingPower, PowerId::KnockdownPower] {
        let mut sim = coop("MPF3");
        let e = enemy(&sim);
        apply(&mut sim, e, id, 2, Some(P0.creature()));
        assert_eq!(hit(&mut sim, e, P0.creature(), 5), 5, "{id:?}: the applier's hits are unchanged");
        assert_eq!(hit(&mut sim, e, P1.creature(), 5), 10, "{id:?}: the teammate hits for double");
    }
}

#[test]
fn sneaky_blocks_on_a_teammates_attack_only() {
    let strikes_i: &[(CardId, u8)] = &[(CardId::StrikeIronclad, 0); 6];
    let strikes_s: &[(CardId, u8)] = &[(CardId::StrikeSilent, 0); 6];
    let mut sim = coop_with("MPF4", [CharacterId::Ironclad, CharacterId::Silent], [strikes_i, strikes_s]);
    apply(&mut sim, P0.creature(), PowerId::SneakyPower, 4, Some(P0.creature()));
    play(&mut sim, P0, CardId::StrikeIronclad);
    assert_eq!(sim.g.creature(P0.creature()).block, 0, "its owner's own attack gives nothing");
    play(&mut sim, P1, CardId::StrikeSilent);
    assert_eq!(sim.g.creature(P0.creature()).block, 4, "a teammate's attack gives block");
    assert_eq!(sim.g.creature(P1.creature()).block, 0);
}

#[test]
fn hammer_time_makes_every_other_living_player_forge() {
    let mut sim = coop_with("MPF5", [CharacterId::Regent, CharacterId::Regent], [&[], &[]]);
    apply(&mut sim, P0.creature(), PowerId::HammerTimePower, 1, Some(P0.creature()));
    assert_eq!(count_in(&sim, P1, CardId::SovereignBlade), 0);
    sim.with_cx(|cx| ForgeCmd::forge(cx, P0, Dec::from_i32(5), None).map(|_| ()));
    assert_eq!(count_in(&sim, P0, CardId::SovereignBlade), 1);
    assert_eq!(count_in(&sim, P1, CardId::SovereignBlade), 1, "the teammate forges too");
    // The teammate forging does not echo back.
    let before = count_in(&sim, P0, CardId::SovereignBlade);
    sim.with_cx(|cx| ForgeCmd::forge(cx, P1, Dec::from_i32(5), None).map(|_| ()));
    assert_eq!(count_in(&sim, P0, CardId::SovereignBlade), before);
}

#[test]
fn beacon_of_hope_shares_half_the_block() {
    let mut sim = coop("MPF6");
    apply(&mut sim, P0.creature(), PowerId::BeaconOfHopePower, 1, Some(P0.creature()));
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P0.creature(), Dec::from_i32(10), ValueProp::UNPOWERED, None).map(|_| ()));
    assert_eq!(sim.g.creature(P0.creature()).block, 10);
    assert_eq!(sim.g.creature(P1.creature()).block, 5, "half to the teammate");
    // Block the teammate gains does not come back.
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P1.creature(), Dec::from_i32(10), ValueProp::UNPOWERED, None).map(|_| ()));
    assert_eq!(sim.g.creature(P0.creature()).block, 10);
}

// ------------------------------------------------------------------ owner filters of player hooks

#[test]
fn entropy_only_transforms_its_owners_hand() {
    let mut sim = coop("MPF7");
    apply(&mut sim, P1.creature(), PowerId::EntropyPower, 1, Some(P1.creature()));
    end_round(&mut sim);
    let who = answer_all(&mut sim);
    assert_eq!(who.first(), Some(&P1), "P1 chooses");
    assert!(who.iter().all(|p| *p == P1), "only P1 is asked: {who:?}");
    assert!(sim.pending_choice().is_none());
    // P0's hand is still the Ironclad starter deck.
    let starter = [CardId::StrikeIronclad, CardId::DefendIronclad, CardId::Bash];
    assert!(sim.g.pc(P0).hand.iter().all(|c| starter.contains(&sim.g.card(*c).id)));
}

#[test]
fn draw_and_energy_powers_only_change_their_owner() {
    let mut sim = coop("MPF8");
    apply(&mut sim, P1.creature(), PowerId::DemesnePower, 1, Some(P1.creature()));
    apply(&mut sim, P0.creature(), PowerId::WasteAwayPower, 1, Some(P0.creature()));
    end_round(&mut sim);
    assert_eq!(sim.g.pc(P0).hand.len(), 5);
    assert_eq!(sim.g.pc(P1).hand.len(), 6, "Demesne: +1 draw for P1");
    assert_eq!(sim.g.pc(P0).energy, 2, "WasteAway: -1 energy for P0");
    assert_eq!(sim.g.pc(P1).energy, 4, "Demesne: +1 energy for P1");
}

#[test]
fn tyranny_exhausts_from_its_owners_hand_only() {
    let mut sim = coop("MPF9");
    apply(&mut sim, P0.creature(), PowerId::TyrannyPower, 1, Some(P0.creature()));
    end_round(&mut sim);
    let who = answer_all(&mut sim);
    assert!(!who.is_empty() && who.iter().all(|p| *p == P0), "{who:?}");
    assert_eq!(sim.g.pc(P0).exhaust.len(), 1);
    assert_eq!(sim.g.pc(P1).exhaust.len(), 0);
    assert_eq!(sim.g.pc(P0).hand.len(), 5, "6 drawn, 1 exhausted");
    assert_eq!(sim.g.pc(P1).hand.len(), 5);
}

#[test]
fn sentry_mode_and_star_next_turn_go_to_their_owner() {
    let mut sim = coop_with("MPF10", [CharacterId::Regent, CharacterId::Necrobinder], [&[], &[]]);
    apply(&mut sim, P1.creature(), PowerId::SentryModePower, 1, Some(P1.creature()));
    apply(&mut sim, P1.creature(), PowerId::StarNextTurnPower, 2, Some(P1.creature()));
    let stars0 = sim.g.pc(P0).stars;
    let stars1 = sim.g.pc(P1).stars;
    end_round(&mut sim);
    assert_eq!(count_in(&sim, P0, CardId::SweepingGaze), 0);
    assert_eq!(count_in(&sim, P1, CardId::SweepingGaze), 1);
    assert_eq!(sim.g.pc(P1).stars, stars1 + 2, "P1 gets the stars");
    assert!(sim.g.pc(P0).stars <= stars0 + 1, "P0 gets only its own per-turn stars");
}

// ------------------------------------------------------------------ card-owner filters

#[test]
fn panache_counts_only_its_owners_cards() {
    let strikes_i: &[(CardId, u8)] = &[(CardId::StrikeIronclad, 0); 6];
    let strikes_s: &[(CardId, u8)] = &[(CardId::StrikeSilent, 0); 6];
    let mut sim = coop_with("MPF11", [CharacterId::Ironclad, CharacterId::Silent], [strikes_i, strikes_s]);
    let p = {
        apply(&mut sim, P0.creature(), PowerId::PanachePower, 10, Some(P0.creature()));
        sim.g.get_power(P0.creature(), PowerId::PanachePower).unwrap()
    };
    let shown = |sim: &Sim| sim.g.power(p).data[0];
    assert_eq!(shown(&sim), 0, "not yet applied");
    play(&mut sim, P1, CardId::StrikeSilent);
    assert_eq!(shown(&sim), 0, "a teammate's card does not count");
    play(&mut sim, P0, CardId::StrikeIronclad);
    assert_eq!(shown(&sim), 1, "its owner's card does");
}

#[test]
fn automation_counts_only_its_owners_draws() {
    let mut sim = coop("MPF12");
    let p = {
        apply(&mut sim, P1.creature(), PowerId::AutomationPower, 1, Some(P1.creature()));
        sim.g.get_power(P1.creature(), PowerId::AutomationPower).unwrap()
    };
    sim.with_cx(|cx| sts2::core::prelude::CardPileCmd::draw(cx, P0, Dec::from_i32(2), false).map(|_| ()));
    assert_eq!(sim.g.power(p).data[0], 0, "P0's draws do not count");
    sim.with_cx(|cx| sts2::core::prelude::CardPileCmd::draw(cx, P1, Dec::from_i32(2), false).map(|_| ()));
    assert_eq!(sim.g.power(p).data[0], -2, "P1's do");
}

#[test]
fn vitruvian_minion_doubles_only_its_holders_minion_cards() {
    let mut sim = coop_with("MPF13", [CharacterId::Necrobinder, CharacterId::Necrobinder], [&[], &[]]);
    sim.with_cx(|cx| sts2::core::prelude::RelicCmd::obtain(cx, P0, RelicId::VitruvianMinion).map(|_| ()));
    let e = enemy(&sim);
    let minion = |sim: &mut Sim, p: PlayerId| {
        let c = sts2::core::combat::create_card(&mut sim.g, p, CardId::MinionStrike);
        sim.g.card(c).tags().contains(sts2::core::types::Tags::MINION).then_some(c)
    };
    let (Some(c0), Some(c1)) = (minion(&mut sim, P0), minion(&mut sim, P1)) else { panic!("MinionStrike is a Minion card") };
    let dmg = |sim: &Sim, c: CardUid| {
        sts2::core::dispatch::modify_damage(
            &sim.g,
            Some(e),
            Some(sim.g.card(c).owner.creature()),
            Dec::from_i32(10),
            ValueProp::MOVE,
            Some(c),
            sts2::core::dispatch::DamageHooks::ALL,
            sts2::core::dispatch::CardPreviewMode::None,
        )
        .0
    };
    assert_eq!(dmg(&sim, c0), Dec::from_i32(20), "the holder's minion card");
    assert_eq!(dmg(&sim, c1), Dec::from_i32(10), "the teammate's is unchanged");
}
