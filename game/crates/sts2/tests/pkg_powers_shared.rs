//! Package `powers-shared`: powers used by several characters / monsters.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, hook, monster, CardCmd, CardPileCmd, CreatureCmd, Dec, OstyCmd, PowerCmd};
use sts2::core::registry::power_b;
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const HITTER: MonsterId = MonsterId::SingleAttackMoveMonster;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

fn start(deck: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    let mut s = game("PS", CharacterId::Ironclad, deck, &[]);
    fight(&mut s, monsters);
    s
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// Three Strikes and two Defends in hand against `monsters`.
fn basic(monsters: &[MonsterId]) -> Sim {
    start(&[(STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], monsters)
}

fn e(sim: &Sim, i: usize) -> CreatureId {
    enemy(sim, i)
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pcs[0].pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
}

fn give(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn apply_by(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32, applier: CreatureId) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(applier), None).map(|_| ()));
}

/// HP loss from a source that is neither a card nor a creature.
fn hurt(sim: &mut Sim, target: CreatureId, n: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, target, Dec::from_i32(n), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None).map(|_| ()));
}

fn kill(sim: &mut Sim, c: CreatureId) {
    sim.with_cx(|cx| CreatureCmd::kill(cx, c, false));
}

fn draw(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CardPileCmd::draw(cx, PlayerId::P0, Dec::from_i32(n), false).map(|_| ()));
}

fn affliction(sim: &Sim, c: CardUid) -> Option<AfflictionId> {
    sim.g.card(c).afflict.as_ref().map(|a| a.id)
}

fn hand(sim: &Sim) -> Vec<CardUid> {
    sim.g.combat().pcs[0].hand.clone()
}

/// `Hook.ModifyDamage` for a powered attack of 10.
fn modified_ten(sim: &Sim, target: CreatureId, dealer: CreatureId) -> Dec {
    hook::modify_damage(&sim.g, Some(target), Some(dealer), Dec::from_i32(10), ValueProp::MOVE, None, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0
}

fn ported(id: PowerId) -> bool {
    power_b(id).ported()
}

// ------------------------------------------------------------------ Artifact / Buffer / Intangible

#[test]
fn artifact_negates_debuffs_only() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::ArtifactPower, 2);
    apply_by(&mut s, en, PowerId::VulnerablePower, 2, P);
    assert_eq!(power(&s, en, PowerId::VulnerablePower), 0);
    assert_eq!(power(&s, en, PowerId::ArtifactPower), 1);
    // A buff passes through and does not use a charge.
    apply_by(&mut s, en, PowerId::StrengthPower, 3, P);
    assert_eq!(power(&s, en, PowerId::StrengthPower), 3);
    assert_eq!(power(&s, en, PowerId::ArtifactPower), 1);
    // Negative Strength counts as a debuff (`GetTypeForAmount`).
    apply_by(&mut s, en, PowerId::StrengthPower, -2, P);
    assert_eq!(power(&s, en, PowerId::StrengthPower), 3);
    assert!(!s.g.has_power(en, PowerId::ArtifactPower));
    // No charges left.
    apply_by(&mut s, en, PowerId::WeakPower, 1, P);
    assert_eq!(power(&s, en, PowerId::WeakPower), 1);
}

#[test]
fn buffer_prevents_hp_loss_and_decrements() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::BufferPower, 2);
    hurt(&mut s, P, 5);
    assert_eq!(player_hp(&s), 80);
    assert_eq!(power(&s, P, PowerId::BufferPower), 1);
    // HP loss of another creature is untouched.
    let en = e(&s, 0);
    let h = hp(&s, en);
    hurt(&mut s, en, 5);
    assert_eq!(hp(&s, en), h - 5);
    assert_eq!(power(&s, P, PowerId::BufferPower), 1);
    hurt(&mut s, P, 50);
    assert_eq!(player_hp(&s), 80);
    assert!(!s.g.has_power(P, PowerId::BufferPower));
    hurt(&mut s, P, 5);
    assert_eq!(player_hp(&s), 75);
}

#[test]
fn intangible_caps_damage_and_hp_loss_at_one() {
    let mut s = basic(&[HITTER]);
    let en = e(&s, 0);
    apply_power(&mut s, P, PowerId::IntangiblePower, 2);
    assert_eq!(modified_ten(&s, P, en), Dec::ONE);
    assert_eq!(modified_ten(&s, en, P), Dec::from_i32(10));
    hurt(&mut s, P, 10);
    assert_eq!(player_hp(&s), 79);
    // The enemy hits for 1; Intangible ticks down at the end of the enemy turn only.
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 78);
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 1);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::IntangiblePower));
    hurt(&mut s, P, 10);
    assert_eq!(player_hp(&s), 67);
}

// ------------------------------------------------------------------ next-turn powers

#[test]
fn block_next_turn_gains_block_after_block_clears() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::BlockNextTurnPower, 7);
    assert_eq!(block(&s, P), 0);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 7);
    assert!(!s.g.has_power(P, PowerId::BlockNextTurnPower));
}

#[test]
fn draw_cards_next_turn_adds_to_the_hand_draw_once() {
    let mut s = start(&of(STRIKE, 20), &[DUMMY]);
    apply_power(&mut s, P, PowerId::DrawCardsNextTurnPower, 2);
    assert_eq!(hand(&s).len(), 5);
    end_turns(&mut s, 1);
    assert_eq!(hand(&s).len(), 7);
    assert!(!s.g.has_power(P, PowerId::DrawCardsNextTurnPower));
    end_turns(&mut s, 1);
    assert_eq!(hand(&s).len(), 5);
}

#[test]
fn energy_next_turn_grants_energy_once() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::EnergyNextTurnPower, 2);
    assert_eq!(s.g.combat().pcs[0].energy, 3);
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].energy, 5);
    assert!(!s.g.has_power(P, PowerId::EnergyNextTurnPower));
    end_turns(&mut s, 1);
    assert_eq!(s.g.combat().pcs[0].energy, 3);
}

#[test]
fn retain_hand_keeps_the_hand_for_one_turn() {
    let mut s = start(&of(STRIKE, 20), &[DUMMY]);
    apply_power(&mut s, P, PowerId::RetainHandPower, 1);
    let before = hand(&s);
    end_turns(&mut s, 1);
    assert_eq!(hand(&s).len(), 10);
    assert_eq!(&hand(&s)[..5], &before[..]);
    assert!(!s.g.has_power(P, PowerId::RetainHandPower));
    end_turns(&mut s, 1);
    assert_eq!(hand(&s).len(), 5);
}

#[test]
fn mayhem_auto_plays_the_top_of_the_draw_pile() {
    let mut s = start(&of(STRIKE, 11), &[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, P, PowerId::MayhemPower, 1);
    let h = hp(&s, en);
    end_turns(&mut s, 1);
    // Hand of 5 drawn, then one Strike auto-played for free.
    assert_eq!(hp(&s, en), h - 6);
    assert_eq!(hand(&s).len(), 5);
    assert_eq!(s.g.combat().pcs[0].energy, 3);
    assert_eq!(s.g.combat().pcs[0].draw.len(), 0);
    assert_eq!(power(&s, P, PowerId::MayhemPower), 1);
}

// ------------------------------------------------------------------ damage powers

#[test]
fn disintegration_damages_its_owner_at_turn_end() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::DisintegrationPower, 4);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 76);
    apply_power(&mut s, P, PowerId::DisintegrationPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 70);
    assert_eq!(power(&s, P, PowerId::DisintegrationPower), 6);
}

#[test]
fn gravity_damages_all_enemies_after_each_card() {
    let mut s = basic(&[DUMMY, DUMMY]);
    let (a, b) = (e(&s, 0), e(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    apply_power(&mut s, P, PowerId::GravityPower, 3);
    play(&mut s, STRIKE, Some(a));
    assert_eq!(hp(&s, a), ha - 6 - 3);
    assert_eq!(hp(&s, b), hb - 3);
    play(&mut s, DEF, None);
    assert_eq!(hp(&s, a), ha - 6 - 6);
    assert_eq!(hp(&s, b), hb - 6);
    assert!(s.g.power(s.g.get_power(P, PowerId::GravityPower).unwrap()).cards.is_empty());
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::GravityPower));
}

#[test]
fn strangle_hurts_its_owner_per_card_the_applier_plays() {
    let mut s = basic(&[DUMMY, DUMMY]);
    let (a, b) = (e(&s, 0), e(&s, 1));
    apply_by(&mut s, a, PowerId::StranglePower, 3, P);
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    s.with_cx(|cx| CreatureCmd::gain_block(cx, a, Dec::from_i32(50), ValueProp::UNPOWERED, None).map(|_| ()));
    play(&mut s, STRIKE, Some(b));
    assert_eq!(hp(&s, b), hb - 6);
    assert_eq!(hp(&s, a), ha - 3, "unblockable");
    play(&mut s, DEF, None);
    assert_eq!(hp(&s, a), ha - 6);
    // One instance per applier.
    apply_by(&mut s, a, PowerId::StranglePower, 2, P);
    assert_eq!(power(&s, a, PowerId::StranglePower), 5);
    apply_by(&mut s, a, PowerId::StranglePower, 1, b);
    assert_eq!(s.g.get_power_instances(a, PowerId::StranglePower).len(), 2);
    play(&mut s, STRIKE, Some(b));
    assert_eq!(hp(&s, a), ha - 6 - 5, "only the player's instance triggers");
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(a, PowerId::StranglePower));
}

#[test]
fn thorns_retaliates_against_powered_attacks() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::ThornsPower, 3);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(player_hp(&s), 77);
    // Unpowered damage does not trigger it.
    s.with_cx(|cx| CreatureCmd::damage_one(cx, en, Dec::from_i32(5), ValueProp::UNPOWERED, Some(P), None).map(|_| ()));
    assert_eq!(player_hp(&s), 77);
    // Thorns damage is blockable.
    play(&mut s, DEF, None);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(player_hp(&s), 77);
    assert_eq!(block(&s, P), 2);
}

#[test]
fn thorns_on_the_player_hits_the_attacker() {
    let mut s = basic(&[HITTER]);
    let en = e(&s, 0);
    let h = hp(&s, en);
    apply_power(&mut s, P, PowerId::ThornsPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 79);
    assert_eq!(hp(&s, en), h - 2);
}

#[test]
fn magic_bomb_explodes_at_its_owners_turn_end() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_by(&mut s, P, PowerId::MagicBombPower, 10, en);
    apply_by(&mut s, P, PowerId::MagicBombPower, 4, en);
    assert_eq!(s.g.get_power_instances(P, PowerId::MagicBombPower).len(), 2, "Instanced");
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 66);
    assert!(!s.g.has_power(P, PowerId::MagicBombPower));
}

#[test]
fn magic_bomb_is_removed_when_its_applier_dies() {
    let mut s = basic(&[DUMMY, MonsterId::TenHpMonster]);
    let en = e(&s, 1);
    apply_by(&mut s, P, PowerId::MagicBombPower, 10, en);
    kill(&mut s, en);
    assert!(!s.g.has_power(P, PowerId::MagicBombPower));
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 80);
}

#[test]
fn leadership_boosts_teammates_only() {
    let mut s = basic(&[DUMMY, DUMMY]);
    let (a, b) = (e(&s, 0), e(&s, 1));
    apply_power(&mut s, a, PowerId::LeadershipPower, 3);
    assert_eq!(modified_ten(&s, P, b), Dec::from_i32(13));
    assert_eq!(modified_ten(&s, P, a), Dec::from_i32(10));
    assert_eq!(modified_ten(&s, b, P), Dec::from_i32(10));
}

#[test]
fn shrink_reduces_attack_damage_by_thirty_percent() {
    let mut s = basic(&[DUMMY, MonsterId::TenHpMonster]);
    let (a, b) = (e(&s, 0), e(&s, 1));
    // Infinite (negative) Shrink from a monster.
    apply_by(&mut s, P, PowerId::ShrinkPower, -1, b);
    assert_eq!(modified_ten(&s, a, P), Dec::from_i32(7));
    assert_eq!(modified_ten(&s, P, a), Dec::from_i32(10));
    let h = hp(&s, a);
    play(&mut s, STRIKE, Some(a));
    assert_eq!(hp(&s, a), h - 4, "6 * 0.7 = 4.2");
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ShrinkPower), -1, "infinite Shrink does not tick down");
    kill(&mut s, b);
    assert!(!s.g.has_power(P, PowerId::ShrinkPower));
}

#[test]
fn finite_shrink_ticks_down_at_its_owners_turn_end() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::ShrinkPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ShrinkPower), 1);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::ShrinkPower));
}

#[test]
fn vigor_is_spent_by_the_first_attack() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    let h = hp(&s, en);
    apply_power(&mut s, P, PowerId::VigorPower, 5);
    apply_by(&mut s, en, PowerId::VulnerablePower, 1, P);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(hp(&s, en), h - 16, "(6 + 5) * 1.5 = 16.5");
    assert!(!s.g.has_power(P, PowerId::VigorPower));
    play(&mut s, STRIKE, Some(en));
    assert_eq!(hp(&s, en), h - 16 - 9);
}

#[test]
fn vigor_applies_to_every_hit_of_one_attack() {
    let mut s = start(&[(CardId::TwinStrike, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
    let en = e(&s, 0);
    let h = hp(&s, en);
    apply_power(&mut s, P, PowerId::VigorPower, 4);
    play(&mut s, CardId::TwinStrike, Some(en));
    assert_eq!(hp(&s, en), h - 2 * (5 + 4));
    assert!(!s.g.has_power(P, PowerId::VigorPower));
}

#[test]
fn vigor_gained_during_the_attack_stays_bound_to_that_command() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    let h = hp(&s, en);
    apply_power(&mut s, P, PowerId::VigorPower, 5);
    // Thorns hits back mid-attack; add Vigor from inside the attack through a direct apply afterwards instead:
    // the command only removes the amount it saw when it started.
    let first = find(&s, PileType::Hand, STRIKE);
    s.with_cx(|cx| {
        let cmd = sts2::core::cmd::attack::create_context(cx, first)?;
        PowerCmd::apply(cx, PowerId::VigorPower, P, Dec::from_i32(2), None, None)?;
        sts2::core::cmd::attack::dispose_context(cx, cmd).map(|_| ())
    });
    assert_eq!(power(&s, P, PowerId::VigorPower), 2);
    // `commandToModify` is never cleared: other cards get nothing, and nothing consumes the rest.
    let other = hand(&s).into_iter().find(|c| *c != first && s.g.card(*c).id == STRIKE).unwrap();
    let idx = hand(&s).iter().position(|c| *c == other).unwrap() as u8;
    s.step(Action::PlayCard { hand: idx, target: Some(en) });
    assert_eq!(hp(&s, en), h - 6);
    assert_eq!(power(&s, P, PowerId::VigorPower), 2);
    // The card of the recorded command still gets the bonus, and keeps it.
    let idx = hand(&s).iter().position(|c| *c == first).unwrap() as u8;
    s.step(Action::PlayCard { hand: idx, target: Some(en) });
    assert_eq!(hp(&s, en), h - 6 - 8);
    assert_eq!(power(&s, P, PowerId::VigorPower), 2);
}

// ------------------------------------------------------------------ Plating / Ritual

#[test]
fn plating_on_the_player_blocks_at_turn_end_and_decays() {
    let mut s = basic(&[HITTER]);
    apply_power(&mut s, P, PowerId::PlatingPower, 4);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 80, "4 block absorbed the 1 damage");
    assert_eq!(power(&s, P, PowerId::PlatingPower), 3);
    end_turns(&mut s, 3);
    assert!(!s.g.has_power(P, PowerId::PlatingPower));
    assert_eq!(player_hp(&s), 80);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 79);
}

#[test]
fn plating_on_an_enemy_does_not_decay_in_round_one() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::PlatingPower, 5);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::PlatingPower), 5);
    assert_eq!(block(&s, en), 5);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::PlatingPower), 4);
    assert_eq!(block(&s, en), 4);
}

#[test]
fn ritual_on_an_enemy_skips_its_first_turn_end() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::RitualPower, 3);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::StrengthPower), 0);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::StrengthPower), 3);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::StrengthPower), 6);
}

#[test]
fn ritual_on_the_player_triggers_at_once() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::RitualPower, 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
}

// ------------------------------------------------------------------ affliction powers

#[test]
fn chains_of_binding_binds_drawn_cards_up_to_its_amount() {
    let mut s = start(&of(STRIKE, 8), &[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, P, PowerId::ChainsOfBindingPower, 2);
    draw(&mut s, 3);
    let h = hand(&s);
    assert_eq!(h.len(), 8);
    assert_eq!(affliction(&s, h[5]), Some(AfflictionId::Bound));
    assert_eq!(affliction(&s, h[6]), Some(AfflictionId::Bound));
    assert_eq!(affliction(&s, h[7]), None, "only Amount cards per turn");
    assert_eq!(s.g.card(h[5]).afflict.as_ref().unwrap().amount, 2);
    // One bound card may be played per turn.
    assert!(card::can_play(&s.g, h[6]));
    s.step(Action::PlayCard { hand: 5, target: Some(en) });
    assert!(!card::can_play(&s.g, h[6]));
    assert!(card::can_play(&s.g, h[7]));
    end_turns(&mut s, 1);
    assert_eq!(affliction(&s, h[6]), None, "cleared at turn end");
    assert_eq!(power(&s, P, PowerId::ChainsOfBindingPower), 2);
}

#[test]
fn confused_randomizes_the_cost_of_drawn_cards() {
    let mut s = start(&of(STRIKE, 8), &[DUMMY]);
    apply_power(&mut s, P, PowerId::ConfusedPower, 1);
    let mut rng = s.g.rngs[Stream::CombatEnergyCosts as usize].clone();
    let expected: Vec<i32> = (0..3).map(|_| rng.next_int(4)).collect();
    draw(&mut s, 3);
    let h = hand(&s);
    let costs: Vec<i32> = h[5..].iter().map(|c| card::cost(&s.g, *c)).collect();
    assert_eq!(costs, expected);
    assert!(costs.iter().all(|c| (0..4).contains(c)));
    assert_eq!(s.g.rngs[Stream::CombatEnergyCosts as usize].counter(), rng.counter());
    assert_eq!(card::cost(&s.g, h[0]), 1, "cards already in hand keep their cost");
}

#[test]
fn galvanic_afflicts_power_cards_and_shocks_on_play() {
    let mut s = start(&[(CardId::Inflame, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::GalvanicPower, 3);
    // BeforeCombatStart afflicts the Power cards already in the piles.
    s.with_cx(|cx| hook::before_combat_start(cx));
    let inflame = find(&s, PileType::Hand, CardId::Inflame);
    assert_eq!(affliction(&s, inflame), Some(AfflictionId::Galvanized));
    assert_eq!(s.g.card(inflame).afflict.as_ref().unwrap().amount, 3);
    assert_eq!(affliction(&s, find(&s, PileType::Hand, STRIKE)), None);
    // A Power card entering combat later is afflicted too.
    let late = give(&mut s, CardId::Inflame);
    assert_eq!(affliction(&s, late), Some(AfflictionId::Galvanized));
    play(&mut s, CardId::Inflame, None);
    assert_eq!(player_hp(&s), 77);
    play(&mut s, STRIKE, Some(en));
    assert_eq!(player_hp(&s), 77);
}

#[test]
fn hex_makes_cards_ethereal_until_the_applier_dies() {
    let mut s = basic(&[DUMMY, MonsterId::TenHpMonster]);
    let en = e(&s, 1);
    apply_by(&mut s, P, PowerId::HexPower, 1, en);
    for c in hand(&s) {
        assert_eq!(affliction(&s, c), Some(AfflictionId::Hexed));
        assert!(card::has_keyword(&s.g, c, Keywords::ETHEREAL));
    }
    let late = give(&mut s, STRIKE);
    assert_eq!(affliction(&s, late), Some(AfflictionId::Hexed));
    kill(&mut s, en);
    assert!(!s.g.has_power(P, PowerId::HexPower));
    for c in hand(&s) {
        assert_eq!(affliction(&s, c), None);
        assert!(!card::has_keyword(&s.g, c, Keywords::ETHEREAL));
    }
}

#[test]
fn ringing_allows_one_card_per_turn() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, P, PowerId::RingingPower, 1);
    let h = hand(&s);
    assert!(h.iter().all(|c| affliction(&s, *c) == Some(AfflictionId::Ringing)));
    assert!(h.iter().all(|c| card::can_play(&s.g, *c)));
    play(&mut s, STRIKE, Some(en));
    assert!(hand(&s).iter().all(|c| !card::can_play(&s.g, *c)));
    let late = give(&mut s, STRIKE);
    assert_eq!(affliction(&s, late), Some(AfflictionId::Ringing));
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::RingingPower));
    assert!(h.iter().all(|c| affliction(&s, *c).is_none()));
}

#[test]
fn smoggy_locks_skills_after_the_first_one() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::SmoggyPower, 1);
    let late0 = give(&mut s, DEF);
    assert_eq!(affliction(&s, late0), None, "no Skill played yet this turn");
    play(&mut s, DEF, None);
    let defends: Vec<CardUid> = hand(&s).into_iter().filter(|c| s.g.card(*c).id == DEF).collect();
    assert_eq!(defends.len(), 2);
    for d in &defends {
        assert_eq!(affliction(&s, *d), Some(AfflictionId::Smog));
        assert!(!card::can_play(&s.g, *d));
    }
    let strike = find(&s, PileType::Hand, STRIKE);
    assert_eq!(affliction(&s, strike), None);
    assert!(card::can_play(&s.g, strike));
    let late = give(&mut s, DEF);
    assert_eq!(affliction(&s, late), Some(AfflictionId::Smog));
    end_turns(&mut s, 1);
    assert!(defends.iter().all(|d| affliction(&s, *d).is_none()));
    assert_eq!(power(&s, P, PowerId::SmoggyPower), 1, "Smoggy itself stays");
}

#[test]
fn tangled_makes_attacks_cost_more_for_a_turn() {
    let mut s = basic(&[DUMMY]);
    apply_power(&mut s, P, PowerId::TangledPower, 1);
    let strike = find(&s, PileType::Hand, STRIKE);
    let defend = find(&s, PileType::Hand, DEF);
    assert_eq!(affliction(&s, strike), Some(AfflictionId::Entangled));
    assert_eq!(affliction(&s, defend), None);
    assert_eq!(card::cost(&s.g, strike), 2);
    assert_eq!(card::cost(&s.g, defend), 1);
    let late = give(&mut s, STRIKE);
    assert_eq!(card::cost(&s.g, late), 2);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::TangledPower));
    assert_eq!(affliction(&s, strike), None);
    assert_eq!(card::cost(&s.g, strike), 1);
}

// ------------------------------------------------------------------ death-related powers

#[test]
fn minion_dies_with_the_last_primary_enemy() {
    let mut s = basic(&[DUMMY, MonsterId::TenHpMonster]);
    let (a, b) = (e(&s, 0), e(&s, 1));
    apply_power(&mut s, b, PowerId::MinionPower, 1);
    assert!(hook::is_secondary_enemy(&s.g, b));
    let p = s.g.get_power(b, PowerId::MinionPower).unwrap();
    assert!(!power_b(PowerId::MinionPower).should_owner_death_trigger_fatal(&s.g, p));
    assert!(!power_b(PowerId::MinionPower).should_power_be_removed_after_owner_death(&s.g, p));
    kill(&mut s, a);
    assert!(s.g.is_dead(b));
}

#[test]
fn illusion_revives_its_owner_on_its_next_move() {
    let mut s = basic(&[DUMMY, HITTER]);
    let en = e(&s, 1);
    let max = s.g.creature(en).max_hp;
    apply_power(&mut s, en, PowerId::IllusionPower, 1);
    assert_eq!(power(&s, en, PowerId::MinionPower), 1, "AfterApplied adds Minion");
    apply_by(&mut s, en, PowerId::VulnerablePower, 2, P);
    apply_power(&mut s, en, PowerId::StrengthPower, 2);
    hurt(&mut s, en, 9999);
    assert_eq!(hp(&s, en), 0);
    assert!(s.g.combat().enemies.contains(&en), "not removed from combat");
    assert!(!s.g.is_hittable(en));
    assert!(!s.g.has_power(en, PowerId::VulnerablePower), "debuffs are removed on death");
    assert_eq!(power(&s, en, PowerId::StrengthPower), 2, "buffs are kept");
    assert_eq!(power(&s, en, PowerId::IllusionPower), 1);
    assert!(!monster::intends_to_attack(&s.g, en));
    // The revive shows a Heal intent and is not a stun.
    assert!(matches!(monster::intents(&s.g, en)[..], [sts2::core::monster::Intent::Heal]));
    assert!(!monster::is_stunned(&s.g, en));
    // Its next move is the revive: full heal, no attack.
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 80);
    assert_eq!(hp(&s, en), max);
    assert!(s.g.is_hittable(en));
    // Then it resumes its move graph (the last logged state: its attack, with 2 Strength).
    assert_eq!(next_move(&s, en), "POKE");
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 77);
}

#[test]
fn die_for_you_redirects_attack_damage_to_osty() {
    let mut s = game("PS", CharacterId::Necrobinder, &of(CardId::StrikeNecrobinder, 5), &[]);
    fight(&mut s, &[HITTER]);
    s.with_cx(|cx| OstyCmd::summon(cx, PlayerId::P0, Dec::from_i32(5), None).map(|_| ()));
    let osty = s.g.osty_of(PlayerId::P0).expect("osty");
    assert_eq!(power(&s, osty, PowerId::DieForYouPower), 1);
    let (ph, oh) = (player_hp(&s), hp(&s, osty));
    // HP loss that is not a powered attack is not redirected.
    hurt(&mut s, P, 2);
    assert_eq!(player_hp(&s), ph - 2);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), ph - 2);
    assert_eq!(hp(&s, osty), oh - 1);
    // Osty stays in combat (and keeps the power) when it dies.
    kill(&mut s, osty);
    assert!(s.g.is_dead(osty));
    assert!(s.g.combat().allies.contains(&osty));
    assert_eq!(power(&s, osty, PowerId::DieForYouPower), 1);
    assert!(!s.g.is_hittable(osty));
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), ph - 3);
}

#[test]
fn sandpit_counts_down_on_enemy_turns_and_kills_its_target() {
    let mut s = basic(&[DUMMY]);
    let en = e(&s, 0);
    apply_power(&mut s, en, PowerId::SandpitPower, 2);
    let p = s.g.get_power(en, PowerId::SandpitPower).unwrap();
    s.g.power_mut(p).target = Some(P);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, en, PowerId::SandpitPower), 1);
    assert_eq!(player_hp(&s), 80);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 0);
    assert!(s.g.lost);
}

#[test]
fn swipe_returns_the_stolen_card_when_its_owner_dies() {
    let mut s = basic(&[DUMMY, MonsterId::TenHpMonster]);
    let en = e(&s, 1);
    apply_power(&mut s, en, PowerId::SwipePower, 1);
    let stolen = find(&s, PileType::Hand, STRIKE);
    let deck_card = s.g.card(stolen).deck_version.expect("deck version");
    let p = s.g.get_power(en, PowerId::SwipePower).unwrap();
    // What `Steal` leaves behind (without freeing the deck card; see the core request).
    s.g.power_mut(p).card = Some(stolen);
    s.g.power_mut(p).target = Some(P);
    s.g.card_mut(deck_card).removed = true;
    kill(&mut s, en);
    assert!(!s.g.card(deck_card).removed, "runState.AddCard");
}

// ------------------------------------------------------------------ marker powers

#[test]
fn marker_powers_are_registered() {
    let mut s = basic(&[DUMMY]);
    for id in [PowerId::FanOfKnivesPower, PowerId::SeekingEdgePower, PowerId::ParryPower] {
        assert!(ported(id));
        apply_power(&mut s, P, id, 1);
        assert_eq!(power(&s, P, id), 1);
    }
    apply_power(&mut s, P, PowerId::ParryPower, 2);
    assert_eq!(power(&s, P, PowerId::ParryPower), 3, "Parry is a counter");
    let _ = CardCmd::upgrade;
}
