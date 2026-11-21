//! Package `ironclad`: Ironclad cards, the powers only they use, their relics and potions.
//! Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
use sts2::core::prelude::{card, combat, hook, CardCmd, CardPileCmd, CreatureCmd, Dec, PlayerCmd, PowerCmd};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

fn energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().pcs[0].energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().pcs[0].energy
}

/// A fight with 20 energy on turn 1 (so costs never get in the way).
fn start(seed: &str, deck: &[(CardId, u8)], relics: &[RelicId], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, CharacterId::Ironclad, deck, relics);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    s
}

fn of(c: CardId, n: usize) -> Vec<(CardId, u8)> {
    vec![(c, 0); n]
}

/// `card` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId, up: u8) -> Sim {
    start("IC", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

/// `card` plus two Strikes and two Defends.
fn mixed(c: CardId, up: u8) -> Sim {
    start("IC", &[(c, up), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY])
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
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

/// Generates a card into the hand through the normal command (hooks included).
fn give(sim: &mut Sim, id: CardId, up: u8) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn top_of_draw(sim: &mut Sim, id: CardId) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, PlayerId::P0, id);
        CardPileCmd::add(cx, c, PileType::Draw, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn exhaust_from_hand(sim: &mut Sim, id: CardId) {
    let c = find(sim, PileType::Hand, id);
    sim.with_cx(|cx| CardCmd::exhaust(cx, c, false));
}

/// The player loses `n` HP from a source that is neither a card nor a creature.
fn hurt(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(n), ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None).map(|_| ()));
}

fn gain_block(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(n), ValueProp::UNPOWERED, None).map(|_| ()));
}

/// Applies a power with the player as applier.
fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

/// Damage dealt to the Big Dummy by playing `c` from a `solo` hand.
fn dealt(c: CardId, up: u8) -> i32 {
    let mut s = solo(c, up);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, c);
    h - hp(&s, e)
}

/// Plays `c` from a `solo` hand and returns the sim.
fn played(c: CardId, up: u8) -> Sim {
    let mut s = solo(c, up);
    go(&mut s, c);
    s
}

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn counter(sim: &Sim, s: Stream) -> i32 {
    sim.g.rngs[s as usize].counter()
}

/// `Hook.ModifyDamage` for a powered attack of 10.
fn modified_ten(sim: &Sim, target: CreatureId, dealer: CreatureId) -> Dec {
    hook::modify_damage(&sim.g, Some(target), Some(dealer), Dec::from_i32(10), ValueProp::MOVE, None, hook::DamageHooks::ALL, hook::CardPreviewMode::None).0
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

// ------------------------------------------------------------------ cards: plain attacks

#[test]
fn bludgeon_damage() {
    assert_eq!(dealt(CardId::Bludgeon, 0), 32);
    assert_eq!(dealt(CardId::Bludgeon, 1), 42);
}

#[test]
fn twin_strike_hits_twice() {
    assert_eq!(dealt(CardId::TwinStrike, 0), 10);
    assert_eq!(dealt(CardId::TwinStrike, 1), 14);
}

#[test]
fn break_damage_and_vulnerable() {
    for (up, dmg, vuln) in [(0, 20, 5), (1, 30, 7)] {
        let mut s = solo(CardId::Break, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Break);
        assert_eq!(h - hp(&s, e), dmg, "the hit lands before Vulnerable is applied");
        assert_eq!(power(&s, e, PowerId::VulnerablePower), vuln);
    }
}

#[test]
fn iron_wave_block_and_damage() {
    for (up, n) in [(0, 5), (1, 7)] {
        let mut s = solo(CardId::IronWave, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::IronWave);
        assert_eq!(block(&s, P), n);
        assert_eq!(h - hp(&s, e), n);
    }
}

#[test]
fn hemokinesis_loses_hp_then_attacks() {
    for (up, dmg) in [(0, 15), (1, 20)] {
        let mut s = solo(CardId::Hemokinesis, up);
        let e = e0(&s);
        let h = hp(&s, e);
        gain_block(&mut s, 5);
        go(&mut s, CardId::Hemokinesis);
        assert_eq!(player_hp(&s), 78, "HP loss is unblockable");
        assert_eq!(block(&s, P), 5);
        assert_eq!(h - hp(&s, e), dmg);
    }
}

#[test]
fn breakthrough_hits_all_and_costs_hp() {
    for (up, dmg) in [(0, 9), (1, 13)] {
        let mut s = start("IC", &[(CardId::Breakthrough, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Breakthrough);
        assert_eq!(player_hp(&s), 79);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
}

#[test]
fn thunderclap_damage_then_vulnerable_to_all() {
    for (up, dmg) in [(0, 4), (1, 7)] {
        let mut s = start("IC", &[(CardId::Thunderclap, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Thunderclap);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
        assert_eq!((power(&s, a, PowerId::VulnerablePower), power(&s, b, PowerId::VulnerablePower)), (1, 1));
    }
}

#[test]
fn conflagration_repeats_on_all_enemies() {
    for (up, dmg) in [(0, 8), (1, 10)] {
        let mut s = start("IC", &[(CardId::Conflagration, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY, DUMMY]);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Conflagration);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
}

#[test]
fn sword_boomerang_draws_one_target_per_hit() {
    for (up, hits) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::SwordBoomerang, up);
        let e = e0(&s);
        let (h, c) = (hp(&s, e), counter(&s, Stream::CombatTargets));
        go(&mut s, CardId::SwordBoomerang);
        assert_eq!(h - hp(&s, e), 3 * hits);
        assert_eq!(counter(&s, Stream::CombatTargets) - c, hits, "NextItem draws even with a single candidate");
    }
}

#[test]
fn uppercut_weak_and_vulnerable() {
    for (up, n) in [(0, 1), (1, 2)] {
        let mut s = solo(CardId::Uppercut, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Uppercut);
        assert_eq!(h - hp(&s, e), 13);
        assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (n, n));
    }
}

#[test]
fn mangle_damage_and_temporary_strength_loss() {
    for (up, dmg, loss) in [(0, 15, 10), (1, 20, 15)] {
        let mut s = solo(CardId::Mangle, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Mangle);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(power(&s, e, PowerId::StrengthPower), -loss);
        assert_eq!(power(&s, e, PowerId::ManglePower), loss);
    }
}

#[test]
fn setup_strike_damage_and_temporary_strength() {
    for (up, dmg, str_) in [(0, 7, 2), (1, 9, 3)] {
        let mut s = solo(CardId::SetupStrike, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::SetupStrike);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(power(&s, P, PowerId::StrengthPower), str_);
        assert_eq!(power(&s, P, PowerId::SetupStrikePower), str_);
    }
}

#[test]
fn fight_me_hits_then_strength_for_both() {
    for (up, dmg, own) in [(0, 10, 3), (1, 12, 4)] {
        let mut s = solo(CardId::FightMe, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::FightMe);
        assert_eq!(h - hp(&s, e), dmg, "Strength is gained after the hits");
        assert_eq!(power(&s, P, PowerId::StrengthPower), own);
        assert_eq!(power(&s, e, PowerId::StrengthPower), 1);
    }
}

#[test]
fn unrelenting_makes_the_next_attack_free() {
    for (up, dmg) in [(0, 14), (1, 20)] {
        let mut s = solo(CardId::Unrelenting, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Unrelenting);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(power(&s, P, PowerId::FreeAttackPower), 1);
        assert_eq!(en(&s), 18);
    }
}

#[test]
fn cinder_exhausts_a_random_hand_card() {
    for (up, dmg) in [(0, 18), (1, 24)] {
        let mut s = solo(CardId::Cinder, up);
        let e = e0(&s);
        let (h, c) = (hp(&s, e), counter(&s, Stream::CombatCardSelection));
        go(&mut s, CardId::Cinder);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF]);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 3);
        assert_eq!(counter(&s, Stream::CombatCardSelection) - c, 1);
    }
}

#[test]
fn cinder_with_empty_hand_draws_no_rng() {
    let mut s = start("IC", &[(CardId::Cinder, 0)], &[], &[DUMMY]);
    let c = counter(&s, Stream::CombatCardSelection);
    go(&mut s, CardId::Cinder);
    assert!(s.g.combat().pcs[0].exhaust.is_empty());
    assert_eq!(counter(&s, Stream::CombatCardSelection), c);
}

// ------------------------------------------------------------------ cards: calculated damage / history

#[test]
fn ashen_strike_scales_with_exhaust_pile() {
    assert_eq!(dealt(CardId::AshenStrike, 0), 6);
    for (up, dmg) in [(0, 12), (1, 14)] {
        let mut s = solo(CardId::AshenStrike, up);
        exhaust_from_hand(&mut s, DEF);
        exhaust_from_hand(&mut s, DEF);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::AshenStrike);
        assert_eq!(h - hp(&s, e), dmg);
    }
}

#[test]
fn body_slam_deals_block_as_damage() {
    for (up, left) in [(0, 19), (1, 20)] {
        let mut s = solo(CardId::BodySlam, up);
        gain_block(&mut s, 13);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::BodySlam);
        assert_eq!(h - hp(&s, e), 13);
        assert_eq!(en(&s), left, "cost 1, upgraded 0");
    }
    assert_eq!(dealt(CardId::BodySlam, 0), 0);
}

#[test]
fn bully_scales_with_target_vulnerable() {
    assert_eq!(dealt(CardId::Bully, 0), 4);
    for (up, dmg) in [(0, 12), (1, 15)] {
        let mut s = solo(CardId::Bully, up);
        let e = e0(&s);
        apply_power(&mut s, e, PowerId::VulnerablePower, 2);
        let h = hp(&s, e);
        go(&mut s, CardId::Bully);
        // (4 + extra * 2 Vulnerable) * 1.5
        assert_eq!(h - hp(&s, e), dmg);
    }
}

#[test]
fn perfected_strike_counts_strikes_in_all_piles() {
    // Itself (in the play pile) + two Strikes in hand.
    for (up, dmg) in [(0, 12), (1, 15)] {
        let mut s = mixed(CardId::PerfectedStrike, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::PerfectedStrike);
        assert_eq!(h - hp(&s, e), dmg);
    }
    // Strikes in the discard and exhaust piles count too.
    let mut s = mixed(CardId::PerfectedStrike, 0);
    let e = e0(&s);
    go(&mut s, STRIKE);
    exhaust_from_hand(&mut s, STRIKE);
    let h = hp(&s, e);
    go(&mut s, CardId::PerfectedStrike);
    assert_eq!(h - hp(&s, e), 12);
}

#[test]
fn dismantle_hits_twice_against_vulnerable() {
    assert_eq!(dealt(CardId::Dismantle, 0), 8);
    assert_eq!(dealt(CardId::Dismantle, 1), 10);
    for (up, dmg) in [(0, 24), (1, 30)] {
        let mut s = solo(CardId::Dismantle, up);
        let e = e0(&s);
        apply_power(&mut s, e, PowerId::VulnerablePower, 1);
        let h = hp(&s, e);
        go(&mut s, CardId::Dismantle);
        assert_eq!(h - hp(&s, e), dmg);
    }
}

#[test]
fn molten_fist_doubles_vulnerable() {
    let mut s = solo(CardId::MoltenFist, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::MoltenFist);
    assert_eq!(h - hp(&s, e), 10);
    assert!(!s.g.has_power(e, PowerId::VulnerablePower));
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::MoltenFist]);
    for (up, dmg) in [(0, 15), (1, 21)] {
        let mut s = solo(CardId::MoltenFist, up);
        let e = e0(&s);
        apply_power(&mut s, e, PowerId::VulnerablePower, 2);
        let h = hp(&s, e);
        go(&mut s, CardId::MoltenFist);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(power(&s, e, PowerId::VulnerablePower), 4);
    }
}

#[test]
fn molten_fist_does_not_apply_to_a_dead_target() {
    let mut s = start("IC", &[(CardId::MoltenFist, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::TenHpMonster, DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 2);
    go(&mut s, CardId::MoltenFist);
    assert!(s.g.is_dead(e));
    assert!(s.in_combat());
}

#[test]
fn spite_repeats_after_losing_hp_this_turn() {
    assert_eq!(dealt(CardId::Spite, 0), 5);
    assert_eq!(dealt(CardId::Spite, 1), 5);
    for (up, dmg) in [(0, 10), (1, 15)] {
        let mut s = solo(CardId::Spite, up);
        hurt(&mut s, 1);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Spite);
        assert_eq!(h - hp(&s, e), dmg);
    }
    // HP lost on an earlier turn does not count.
    let mut s = solo(CardId::Spite, 0);
    hurt(&mut s, 1);
    end_turns(&mut s, 1);
    energy(&mut s, 5);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Spite);
    assert_eq!(h - hp(&s, e), 5);
}

#[test]
fn tear_asunder_hits_once_per_hp_loss_this_combat() {
    assert_eq!(dealt(CardId::TearAsunder, 0), 5);
    for (up, dmg) in [(0, 15), (1, 21)] {
        let mut s = solo(CardId::TearAsunder, up);
        hurt(&mut s, 1);
        end_turns(&mut s, 1);
        energy(&mut s, 5);
        hurt(&mut s, 1);
        // Fully blocked hits do not count.
        gain_block(&mut s, 5);
        s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(2), ValueProp::MOVE, None, None).map(|_| ()));
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::TearAsunder);
        assert_eq!(h - hp(&s, e), dmg, "1 + two unblocked hits over the whole combat");
    }
}

#[test]
fn pacts_end_needs_three_exhausted_cards() {
    assert_eq!(dealt(CardId::PactsEnd, 0), 0);
    for (up, dmg) in [(0, 17), (1, 23)] {
        let mut s = solo(CardId::PactsEnd, up);
        exhaust_from_hand(&mut s, DEF);
        exhaust_from_hand(&mut s, DEF);
        let e = e0(&s);
        let h = hp(&s, e);
        exhaust_from_hand(&mut s, DEF);
        go(&mut s, CardId::PactsEnd);
        assert_eq!(h - hp(&s, e), dmg);
    }
}

#[test]
fn rampage_grows_per_play_and_survives_a_downgrade() {
    for (up, second, third) in [(0, 14, 19), (1, 18, 27)] {
        let mut s = solo(CardId::Rampage, up);
        let e = e0(&s);
        let mut h = hp(&s, e);
        let mut seen = Vec::new();
        for _ in 0..3 {
            go(&mut s, CardId::Rampage);
            seen.push(h - hp(&s, e));
            h = hp(&s, e);
            let c = find(&s, PileType::Discard, CardId::Rampage);
            s.with_cx(|cx| CardPileCmd::add_to(cx, c, PileType::Hand).map(|_| ()));
        }
        assert_eq!(seen, vec![9, second, third]);
        // AfterDowngraded: Damage = canonical 9 + everything gained from plays.
        let c = find(&s, PileType::Hand, CardId::Rampage);
        let gained = third - 9 + (second - 9);
        CardCmd::downgrade(&mut s.g, c);
        assert_eq!(s.g.card(c).var_int(Var::Damage), 9 + gained);
        assert_eq!(s.g.card(c).var_int(Var::Increase), 5);
    }
}

#[test]
fn feed_raises_max_hp_on_a_kill() {
    for (up, gain) in [(0, 3), (1, 4)] {
        let mut s = start("IC", &[(CardId::Feed, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[MonsterId::TenHpMonster, DUMMY]);
        go(&mut s, CardId::Feed);
        assert!(s.g.is_dead(enemy(&s, 0)) || s.g.combat().enemies.len() == 1);
        assert_eq!(s.g.creature(P).max_hp, 80 + gain);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Feed]);
    }
    let mut s = solo(CardId::Feed, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Feed);
    assert_eq!(h - hp(&s, e), 10);
    assert_eq!(s.g.creature(P).max_hp, 80);
}

#[test]
fn fiend_fire_exhausts_the_hand_and_hits_per_card() {
    for (up, dmg) in [(0, 28), (1, 40)] {
        let mut s = solo(CardId::FiendFire, up);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::FiendFire);
        assert_eq!(h - hp(&s, e), dmg);
        assert!(s.g.combat().pcs[0].hand.is_empty());
        assert_eq!(s.g.combat().pcs[0].exhaust.len(), 5, "four Defends and Fiend Fire itself");
    }
}

#[test]
fn pillage_draws_until_a_non_attack() {
    for (up, dmg) in [(0, 6), (1, 9)] {
        let mut s = solo(CardId::Pillage, up);
        // Top of the draw pile: Strike, Strike, Defend, Strike.
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, DEF);
        top_of_draw(&mut s, STRIKE);
        top_of_draw(&mut s, STRIKE);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Pillage);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 4 + 3);
        assert_eq!(pile_ids(&s, PileType::Draw), vec![STRIKE]);
    }
}

#[test]
fn pillage_stops_when_the_hand_is_full() {
    let mut s = solo(CardId::Pillage, 0);
    for _ in 0..4 {
        give(&mut s, DEF, 0);
    }
    for _ in 0..4 {
        top_of_draw(&mut s, STRIKE);
    }
    go(&mut s, CardId::Pillage);
    // 8 cards in hand after Pillage leaves; two Strikes fill it to 10.
    assert_eq!(s.g.combat().pcs[0].hand.len(), 10);
    assert_eq!(s.g.combat().pcs[0].draw.len(), 2);
}

#[test]
fn thrash_absorbs_a_random_attack_from_hand() {
    for (up, dmg, after) in [(0, 8, 10), (1, 12, 12)] {
        let mut s = start("IC", &[(CardId::Thrash, up), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
        let e = e0(&s);
        let (h, c) = (hp(&s, e), counter(&s, Stream::CombatCardSelection));
        go(&mut s, CardId::Thrash);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![STRIKE]);
        assert_eq!(counter(&s, Stream::CombatCardSelection) - c, 1);
        let t = find(&s, PileType::Discard, CardId::Thrash);
        assert_eq!(s.g.card(t).var_int(Var::Damage), after, "own damage + the Strike's 6");
    }
}

#[test]
fn thrash_uses_the_absorbed_cards_modified_damage() {
    let mut s = start("IC", &[(CardId::Thrash, 0), (STRIKE, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::StrengthPower, 2);
    go(&mut s, CardId::Thrash);
    let t = find(&s, PileType::Discard, CardId::Thrash);
    assert_eq!(s.g.card(t).var_int(Var::Damage), 4 + 6 + 2);
}

// ------------------------------------------------------------------ cards: block / self-damage / energy

#[test]
fn blood_wall_hp_loss_then_block() {
    for (up, blk) in [(0, 16), (1, 20)] {
        let s = played(CardId::BloodWall, up);
        assert_eq!(player_hp(&s), 78);
        assert_eq!(block(&s, P), blk);
    }
}

#[test]
fn bloodletting_trades_hp_for_energy() {
    for (up, gain) in [(0, 2), (1, 3)] {
        let s = played(CardId::Bloodletting, up);
        assert_eq!(player_hp(&s), 77);
        assert_eq!(en(&s), 20 + gain);
    }
}

#[test]
fn offering_hp_energy_and_cards() {
    for (up, cards) in [(0, 3), (1, 5)] {
        let mut s = start("IC", &of(STRIKE, 12), &[], &[DUMMY]);
        give(&mut s, CardId::Offering, up);
        go(&mut s, CardId::Offering);
        assert_eq!(player_hp(&s), 74);
        assert_eq!(en(&s), 22);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 5 + cards);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Offering]);
    }
}

#[test]
fn impervious_block() {
    for (up, blk) in [(0, 30), (1, 40)] {
        let s = played(CardId::Impervious, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Impervious]);
    }
}

#[test]
fn not_yet_heals() {
    for (up, heal) in [(0, 10), (1, 13)] {
        let mut s = solo(CardId::NotYet, up);
        hurt(&mut s, 30);
        go(&mut s, CardId::NotYet);
        assert_eq!(player_hp(&s), 50 + heal);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::NotYet]);
    }
}

#[test]
fn colossus_block_and_power() {
    for (up, blk) in [(0, 5), (1, 8)] {
        let s = played(CardId::Colossus, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(power(&s, P, PowerId::ColossusPower), 1);
    }
}

#[test]
fn flame_barrier_block_and_power() {
    for (up, blk, back) in [(0, 12, 4), (1, 16, 6)] {
        let s = played(CardId::FlameBarrier, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(power(&s, P, PowerId::FlameBarrierPower), back);
    }
}

#[test]
fn taunt_block_and_vulnerable() {
    for (up, blk, vuln) in [(0, 7, 1), (1, 8, 2)] {
        let s = played(CardId::Taunt, up);
        assert_eq!(block(&s, P), blk);
        assert_eq!(power(&s, e0(&s), PowerId::VulnerablePower), vuln);
    }
}

#[test]
fn tremble_vulnerable() {
    for (up, vuln) in [(0, 3), (1, 4)] {
        let s = played(CardId::Tremble, up);
        assert_eq!(power(&s, e0(&s), PowerId::VulnerablePower), vuln);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Tremble]);
    }
}

#[test]
fn dominate_strength_equals_targets_vulnerable() {
    for (up, n) in [(0, 1), (1, 2)] {
        let s = played(CardId::Dominate, up);
        assert_eq!(power(&s, e0(&s), PowerId::VulnerablePower), n);
        assert_eq!(power(&s, P, PowerId::StrengthPower), n);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Dominate]);
    }
    let mut s = solo(CardId::Dominate, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 3);
    go(&mut s, CardId::Dominate);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 4, "counts the Vulnerable it just applied");
}

#[test]
fn evil_eye_blocks_twice_after_an_exhaust() {
    for (up, blk) in [(0, 8), (1, 11)] {
        let s = played(CardId::EvilEye, up);
        assert_eq!(block(&s, P), blk);
        let mut s = solo(CardId::EvilEye, up);
        exhaust_from_hand(&mut s, DEF);
        go(&mut s, CardId::EvilEye);
        assert_eq!(block(&s, P), 2 * blk);
    }
}

#[test]
fn forgotten_ritual_needs_an_exhaust_this_turn() {
    let s = played(CardId::ForgottenRitual, 0);
    assert_eq!(en(&s), 19);
    for (up, gain) in [(0, 3), (1, 4)] {
        let mut s = solo(CardId::ForgottenRitual, up);
        exhaust_from_hand(&mut s, DEF);
        go(&mut s, CardId::ForgottenRitual);
        assert_eq!(en(&s), 19 + gain);
        assert!(pile_ids(&s, PileType::Exhaust).contains(&CardId::ForgottenRitual));
    }
    // An exhaust on a previous turn does not count.
    let mut s = solo(CardId::ForgottenRitual, 0);
    exhaust_from_hand(&mut s, DEF);
    end_turns(&mut s, 1);
    energy(&mut s, 20);
    go(&mut s, CardId::ForgottenRitual);
    assert_eq!(en(&s), 19);
}

#[test]
fn expect_a_fight_energy_per_attack_in_hand() {
    for (up, left) in [(0, 20 - 2 + 3), (1, 20 - 1 + 3)] {
        let mut s = start("IC", &[(CardId::ExpectAFight, up), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (DEF, 0)], &[], &[DUMMY]);
        go(&mut s, CardId::ExpectAFight);
        assert_eq!(en(&s), left);
        assert_eq!(power(&s, P, PowerId::NoEnergyGainPower), 1);
    }
}

#[test]
fn second_wind_exhausts_non_attacks_for_block() {
    for (up, blk) in [(0, 10), (1, 14)] {
        let mut s = mixed(CardId::SecondWind, up);
        go(&mut s, CardId::SecondWind);
        assert_eq!(block(&s, P), blk);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF, DEF]);
        assert_eq!(hand_ids(&s), vec![STRIKE, STRIKE]);
    }
}

#[test]
fn brand_hp_loss_exhaust_choice_then_strength() {
    for (up, str_) in [(0, 1), (1, 2)] {
        let mut s = mixed(CardId::Brand, up);
        go(&mut s, CardId::Brand);
        assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
        assert_eq!(player_hp(&s), 79);
        assert!(!s.g.has_power(P, PowerId::StrengthPower), "Strength comes after the choice");
        pick_card(&mut s, STRIKE);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![STRIKE]);
        assert_eq!(power(&s, P, PowerId::StrengthPower), str_);
        assert_eq!(player_hp(&s), 79, "replay must not repeat the HP loss");
    }
    // Empty hand: no choice, still gains Strength.
    let mut s = start("IC", &[(CardId::Brand, 0)], &[], &[DUMMY]);
    go(&mut s, CardId::Brand);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
}

// ------------------------------------------------------------------ cards: generation / auto-play / transforms

#[test]
fn cascade_auto_plays_x_cards_from_the_draw_pile() {
    for (up, plays) in [(0, 2), (1, 3)] {
        let mut s = start("IC", &of(STRIKE, 8), &[], &[DUMMY]);
        give(&mut s, CardId::Cascade, up);
        energy(&mut s, 2);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Cascade);
        assert_eq!(en(&s), 0);
        assert_eq!(h - hp(&s, e), 6 * plays);
        assert_eq!(s.g.combat().pcs[0].draw.len() as i32, 3 - plays);
        assert!(s.g.combat().pcs[0].exhaust.is_empty(), "forceExhaust: false");
    }
}

#[test]
fn infernal_blade_generates_a_free_attack() {
    for (up, left) in [(0, 19), (1, 20)] {
        let mut s = solo(CardId::InfernalBlade, up);
        let c = counter(&s, Stream::CombatCardGeneration);
        go(&mut s, CardId::InfernalBlade);
        assert_eq!(en(&s), left);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::InfernalBlade]);
        let hand = s.g.combat().pcs[0].hand.clone();
        assert_eq!(hand.len(), 5);
        let new = *hand.last().unwrap();
        let def = s.g.card(new).def();
        assert_eq!(def.ty, CardType::Attack);
        assert_eq!(def.pool, Some(CardPoolId::IroncladCardPool));
        assert!(!matches!(def.rarity, CardRarity::Basic | CardRarity::Ancient | CardRarity::Event));
        assert_eq!(cost(&s, new), 0);
        assert!(counter(&s, Stream::CombatCardGeneration) > c, "the whole pool is shuffled");
        // Free only this turn.
        if def.cost > 0 {
            end_turns(&mut s, 1);
            assert_eq!(s.g.card(new).cost.mods.len(), 0);
        }
    }
}

#[test]
fn stoke_replaces_the_hand_with_random_cards() {
    for up in [0, 1] {
        let mut s = solo(CardId::Stoke, up);
        let c = counter(&s, Stream::CombatCardGeneration);
        go(&mut s, CardId::Stoke);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF; 4]);
        let hand = s.g.combat().pcs[0].hand.clone();
        assert_eq!(hand.len(), 4);
        assert_eq!(counter(&s, Stream::CombatCardGeneration) - c, 4, "one independent pick per exhausted card");
        for h in hand {
            let ci = s.g.card(h);
            assert_eq!(ci.def().pool, Some(CardPoolId::IroncladCardPool));
            assert!(!matches!(ci.rarity(), CardRarity::Basic | CardRarity::Ancient | CardRarity::Event));
            assert_eq!(ci.is_upgraded(), up == 1);
        }
        assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Stoke]);
    }
}

#[test]
fn primal_force_turns_attacks_into_giant_rocks() {
    for up in [0, 1] {
        let mut s = mixed(CardId::PrimalForce, up);
        go(&mut s, CardId::PrimalForce);
        assert_eq!(count_in(&s, PileType::Hand, CardId::GiantRock), 2);
        assert_eq!(count_in(&s, PileType::Hand, DEF), 2);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), 0);
        for c in s.g.combat().pcs[0].hand.clone() {
            if s.g.card(c).id == CardId::GiantRock {
                assert_eq!(s.g.card(c).is_upgraded(), up == 1);
            }
        }
    }
}

#[test]
fn drum_of_battle_draws_and_refunds_energy_when_exhausted() {
    for (up, gain) in [(0, 2), (1, 3)] {
        let mut s = start("IC", &of(STRIKE, 10), &[], &[DUMMY]);
        give(&mut s, CardId::DrumOfBattle, up);
        go(&mut s, CardId::DrumOfBattle);
        assert_eq!(s.g.combat().pcs[0].hand.len(), 7);
        assert_eq!(en(&s), 19);
        let c = find(&s, PileType::Discard, CardId::DrumOfBattle);
        s.with_cx(|cx| CardCmd::exhaust(cx, c, false));
        assert_eq!(en(&s), 19 + gain);
        // Exhausting some other card does nothing.
        exhaust_from_hand(&mut s, STRIKE);
        assert_eq!(en(&s), 19 + gain);
    }
}

#[test]
fn howl_from_beyond_plays_itself_from_the_exhaust_pile() {
    for (up, dmg) in [(0, 16), (1, 21)] {
        assert_eq!(dealt(CardId::HowlFromBeyond, up), dmg);
        let mut s = solo(CardId::HowlFromBeyond, up);
        exhaust_from_hand(&mut s, CardId::HowlFromBeyond);
        let e = e0(&s);
        let h = hp(&s, e);
        end_turns(&mut s, 1);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::HowlFromBeyond), 0);
    }
    // Not from the hand.
    let mut s = solo(CardId::HowlFromBeyond, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    assert_eq!(hp(&s, e), h);
}

#[test]
fn stomp_costs_less_per_attack_played_this_turn() {
    let mut s = mixed(CardId::Stomp, 0);
    let stomp = find(&s, PileType::Hand, CardId::Stomp);
    assert_eq!(cost(&s, stomp), 3);
    go(&mut s, DEF);
    assert_eq!(cost(&s, stomp), 3, "skills do not count");
    go(&mut s, STRIKE);
    assert_eq!(cost(&s, stomp), 2);
    go(&mut s, STRIKE);
    assert_eq!(cost(&s, stomp), 1);
    // A Stomp entering combat now is discounted by the attacks already finished this turn.
    let late = give(&mut s, CardId::Stomp, 0);
    assert_eq!(cost(&s, late), 1);
    let e = e0(&s);
    let (h, e_before) = (hp(&s, e), en(&s));
    go(&mut s, CardId::Stomp);
    assert_eq!(h - hp(&s, e), 12);
    assert_eq!(e_before - en(&s), 1);
    // The other Stomp saw that attack too.
    assert_eq!(cost(&s, late), 0);
    // The discount lasts one turn.
    end_turns(&mut s, 1);
    assert_eq!(cost(&s, stomp), 3);
    assert_eq!(cost(&s, late), 3);
    assert_eq!(dealt(CardId::Stomp, 1), 15);
}

#[test]
fn stomp_clone_gets_no_entry_discount() {
    let mut s = mixed(CardId::Stomp, 0);
    go(&mut s, STRIKE);
    let stomp = find(&s, PileType::Hand, CardId::Stomp);
    let clone = s.with_cx(|cx| {
        let c = card::create_clone(cx.g, stomp);
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    });
    // The clone copies the original's -1 but AfterCardEnteredCombat adds nothing on top.
    assert_eq!(cost(&s, stomp), 2);
    assert_eq!(cost(&s, clone), 2);
}

// ------------------------------------------------------------------ cards: power cards

fn assert_applies(c: CardId, power_id: PowerId, base: i32, upgraded: i32, cost_base: i32, cost_up: i32) {
    for (up, amount, cost) in [(0, base, cost_base), (1, upgraded, cost_up)] {
        let s = played(c, up);
        assert_eq!(power(&s, P, power_id), amount, "{c:?}+{up}");
        assert_eq!(20 - en(&s), cost, "{c:?}+{up} cost");
    }
}

fn innate(c: CardId, up: u8) -> bool {
    let s = solo(c, up);
    let u = find(&s, PileType::Hand, c);
    s.g.card(u).keywords.contains(Keywords::INNATE)
}

#[test]
fn aggression_card() {
    assert_applies(CardId::Aggression, PowerId::AggressionPower, 1, 1, 1, 1);
    assert!(!innate(CardId::Aggression, 0));
    assert!(innate(CardId::Aggression, 1));
}

#[test]
fn barricade_card() {
    assert_applies(CardId::Barricade, PowerId::BarricadePower, 1, 1, 3, 2);
}

#[test]
fn corruption_card() {
    assert_applies(CardId::Corruption, PowerId::CorruptionPower, 1, 1, 3, 2);
}

#[test]
fn crimson_mantle_card_applies_power() {
    // Blocked: `IncrementSelfDamage()` is not ported, see port/core_requests/ironclad.md.
    assert_applies(CardId::CrimsonMantle, PowerId::CrimsonMantlePower, 8, 10, 1, 1);
}

#[test]
fn cruelty_card() {
    assert_applies(CardId::Cruelty, PowerId::CrueltyPower, 25, 50, 1, 1);
}

#[test]
fn dark_embrace_card() {
    assert_applies(CardId::DarkEmbrace, PowerId::DarkEmbracePower, 1, 1, 2, 1);
}

#[test]
fn demon_form_card() {
    assert_applies(CardId::DemonForm, PowerId::DemonFormPower, 2, 3, 3, 3);
}

#[test]
fn feel_no_pain_card() {
    assert_applies(CardId::FeelNoPain, PowerId::FeelNoPainPower, 3, 4, 1, 1);
}

#[test]
fn hellraiser_card() {
    assert_applies(CardId::Hellraiser, PowerId::HellraiserPower, 1, 1, 2, 1);
}

#[test]
fn inferno_card_applies_power() {
    // Blocked: `IncrementSelfDamage()` is not ported, see port/core_requests/ironclad.md.
    assert_applies(CardId::Inferno, PowerId::InfernoPower, 6, 9, 1, 1);
}

#[test]
fn juggernaut_card() {
    assert_applies(CardId::Juggernaut, PowerId::JuggernautPower, 6, 8, 2, 2);
}

#[test]
fn juggling_card() {
    assert_applies(CardId::Juggling, PowerId::JugglingPower, 1, 1, 1, 1);
    assert!(!innate(CardId::Juggling, 0));
    assert!(innate(CardId::Juggling, 1));
}

#[test]
fn one_two_punch_card() {
    assert_applies(CardId::OneTwoPunch, PowerId::OneTwoPunchPower, 1, 2, 1, 1);
}

#[test]
fn pyre_card() {
    assert_applies(CardId::Pyre, PowerId::PyrePower, 1, 2, 2, 2);
}

#[test]
fn rage_card() {
    assert_applies(CardId::Rage, PowerId::RagePower, 3, 5, 0, 0);
}

#[test]
fn rupture_card() {
    assert_applies(CardId::Rupture, PowerId::RupturePower, 1, 2, 1, 1);
}

#[test]
fn stampede_card() {
    assert_applies(CardId::Stampede, PowerId::StampedePower, 1, 1, 2, 1);
}

#[test]
fn stone_armor_card() {
    assert_applies(CardId::StoneArmor, PowerId::PlatingPower, 4, 6, 1, 1);
}

#[test]
fn unmovable_card() {
    assert_applies(CardId::Unmovable, PowerId::UnmovablePower, 1, 1, 2, 1);
}

#[test]
fn vicious_card() {
    assert_applies(CardId::Vicious, PowerId::ViciousPower, 1, 2, 1, 1);
}

#[test]
fn multiplayer_only_cards_never_appear() {
    for c in [CardId::DemonicShield, CardId::Tank] {
        assert_eq!(c.def().mp, MpConstraint::MultiplayerOnly);
        assert!(!sts2::core::factory::unlocked_cards(CardPoolId::IroncladCardPool).contains(&c));
    }
}

// ------------------------------------------------------------------ powers

#[test]
fn aggression_power_returns_upgraded_attacks_from_discard() {
    for amount in [1, 2] {
        let mut s = start("AG", &of(STRIKE, 5), &[], &[DUMMY]);
        apply_power(&mut s, P, PowerId::AggressionPower, amount);
        let c = counter(&s, Stream::CombatCardSelection);
        end_turns(&mut s, 1);
        // The whole 5-card discard pile is shuffled (4 draws), then `amount` cards return upgraded.
        assert_eq!(counter(&s, Stream::CombatCardSelection) - c, 4);
        let hand = s.g.combat().pcs[0].hand.clone();
        assert_eq!(hand.len(), 5);
        assert_eq!(hand.iter().filter(|c| s.g.card(**c).is_upgraded()).count() as i32, amount);
    }
}

#[test]
fn aggression_power_ignores_skills() {
    let mut s = start("AG", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::AggressionPower, 1);
    end_turns(&mut s, 1);
    assert!(s.g.combat().pcs[0].hand.iter().all(|c| !s.g.card(*c).is_upgraded()));
}

#[test]
fn barricade_power_keeps_block() {
    let mut s = start("BA", &of(DEF, 5), &[], &[DUMMY]);
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 0);
    let mut s = start("BA", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::BarricadePower, 1);
    go(&mut s, DEF);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 5);
}

#[test]
fn colossus_power_halves_damage_from_vulnerable_dealers() {
    let mut s = start("CO", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::ColossusPower, 2);
    assert_eq!(modified_ten(&s, P, e), Dec::from_i32(10));
    apply_power(&mut s, e, PowerId::VulnerablePower, 5);
    assert_eq!(modified_ten(&s, P, e), Dec::from_i32(5));
    // Ticks down at the end of the enemy turn.
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ColossusPower), 1);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::ColossusPower));
}

#[test]
fn corruption_power_makes_skills_free_and_exhausts_them() {
    let mut s = mixed(CardId::Bash, 0);
    apply_power(&mut s, P, PowerId::CorruptionPower, 1);
    let d = find(&s, PileType::Hand, DEF);
    let st = find(&s, PileType::Hand, STRIKE);
    assert_eq!(cost(&s, d), 0);
    assert_eq!(cost(&s, st), 1);
    go(&mut s, DEF);
    assert_eq!(en(&s), 20);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![DEF]);
    go(&mut s, STRIKE);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![STRIKE]);
}

#[test]
fn crimson_mantle_power_self_damage_then_block_each_turn() {
    let mut s = start("CM", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::CrimsonMantlePower, 8);
    let p = s.g.get_power(P, PowerId::CrimsonMantlePower).unwrap();
    // `IncrementSelfDamage()` twice (slot `SELF_DAMAGE`).
    s.g.power_mut(p).data[0] = 2;
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 78);
    assert_eq!(block(&s, P), 8);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 76);
    assert_eq!(block(&s, P), 8);
}

#[test]
fn cruelty_power_raises_the_vulnerable_multiplier() {
    let mut s = start("CR", &of(STRIKE, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::CrueltyPower, 50);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 12, "6 * (1.5 + 50/100)");
}

#[test]
fn dark_embrace_power_draws_on_exhaust() {
    let mut s = start("DE", &of(STRIKE, 10), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::DarkEmbracePower, 1);
    exhaust_from_hand(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 5);
    // Ethereal exhausts are counted and paid out at the end of the turn.
    let c = s.g.combat().pcs[0].hand[0];
    s.with_cx(|cx| CardCmd::exhaust(cx, c, true));
    assert_eq!(s.g.combat().pcs[0].hand.len(), 4);
    let p = s.g.get_power(P, PowerId::DarkEmbracePower).unwrap();
    assert_eq!(s.g.power(p).data[0], 1);
    let drawn_before = s.g.history().iter().filter(|e| matches!(e.kind, HistoryKind::CardDrawn { .. })).count();
    end_turns(&mut s, 1);
    assert_eq!(s.g.power(p).data[0], 0);
    let drawn = s.g.history().iter().filter(|e| matches!(e.kind, HistoryKind::CardDrawn { .. })).count() - drawn_before;
    assert_eq!(drawn, 1 + 5, "one deferred draw plus the next hand");
}

#[test]
fn demon_form_power_strength_each_turn() {
    let mut s = start("DF", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::DemonFormPower, 2);
    assert!(!s.g.has_power(P, PowerId::StrengthPower));
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 4);
}

#[test]
fn feel_no_pain_power_block_on_exhaust() {
    let mut s = start("FN", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::FeelNoPainPower, 3);
    exhaust_from_hand(&mut s, DEF);
    assert_eq!(block(&s, P), 3);
    exhaust_from_hand(&mut s, DEF);
    assert_eq!(block(&s, P), 6);
}

#[test]
fn flame_barrier_power_burns_attackers_and_expires() {
    let mut s = start("FB", &of(DEF, 5), &[], &[MonsterId::SingleAttackMoveMonster]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::FlameBarrierPower, 4);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 79);
    assert_eq!(h - hp(&s, e), 4);
    assert!(!s.g.has_power(P, PowerId::FlameBarrierPower), "removed at the end of the enemy turn");
}

#[test]
fn flame_barrier_power_ignores_unpowered_damage() {
    let mut s = start("FB", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::FlameBarrierPower, 4);
    let h = hp(&s, e);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::UNPOWERED, Some(e), None).map(|_| ()));
    assert_eq!(hp(&s, e), h);
    // Fully blocked powered attacks still trigger it.
    gain_block(&mut s, 10);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::MOVE, Some(e), None).map(|_| ()));
    assert_eq!(h - hp(&s, e), 4);
    // Still there at the end of the player's own turn.
    assert!(s.g.has_power(P, PowerId::FlameBarrierPower));
}

#[test]
fn free_attack_power_pays_for_one_attack() {
    let mut s = mixed(CardId::Bash, 0);
    apply_power(&mut s, P, PowerId::FreeAttackPower, 1);
    let (st, d) = (find(&s, PileType::Hand, STRIKE), find(&s, PileType::Hand, DEF));
    assert_eq!(cost(&s, st), 0);
    assert_eq!(cost(&s, d), 1);
    go(&mut s, DEF);
    assert_eq!(power(&s, P, PowerId::FreeAttackPower), 1, "skills do not consume it");
    go(&mut s, STRIKE);
    assert_eq!(en(&s), 19);
    assert!(!s.g.has_power(P, PowerId::FreeAttackPower));
    let st2 = find(&s, PileType::Hand, STRIKE);
    assert_eq!(cost(&s, st2), 1);
}

#[test]
fn free_attack_power_only_discounts_hand_and_play_piles() {
    let mut s = start("FA", &of(STRIKE, 8), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::FreeAttackPower, 1);
    let in_draw = s.g.combat().pcs[0].draw[0];
    let in_hand = s.g.combat().pcs[0].hand[0];
    assert_eq!(cost(&s, in_draw), 1);
    assert_eq!(cost(&s, in_hand), 0);
}

#[test]
fn guarded_power_halves_damage_and_ends_with_its_applier() {
    let mut s = start("GU", &of(DEF, 5), &[], &[MonsterId::TenHpMonster, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    s.with_cx(|cx| PowerCmd::apply(cx, PowerId::GuardedPower, P, Dec::ONE, Some(a), None).map(|_| ()));
    assert_eq!(modified_ten(&s, P, b), Dec::from_i32(5));
    assert_eq!(modified_ten(&s, b, P), Dec::from_i32(10));
    s.with_cx(|cx| CreatureCmd::kill(cx, a, false));
    assert!(!s.g.has_power(P, PowerId::GuardedPower));
}

#[test]
fn hellraiser_power_auto_plays_drawn_strikes() {
    let mut s = start("HR", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::HellraiserPower, 1);
    top_of_draw(&mut s, DEF);
    top_of_draw(&mut s, STRIKE);
    let h = hp(&s, e);
    s.with_cx(|cx| CardPileCmd::draw(cx, PlayerId::P0, Dec::from_i32(2), false).map(|_| ()));
    assert_eq!(h - hp(&s, e), 6);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![STRIKE]);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6, "the Defend is drawn normally");
    assert_eq!(en(&s), 20, "auto-play is free");
}

#[test]
fn inferno_power_self_damage_and_retaliation() {
    let mut s = start("IN", &of(DEF, 5), &[], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, P, PowerId::InfernoPower, 6);
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    hurt(&mut s, 1);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (6, 6));
    // Blocked damage does not trigger it.
    gain_block(&mut s, 5);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::MOVE, None, None).map(|_| ()));
    assert_eq!(ha - hp(&s, a), 6);
    // `IncrementSelfDamage()` twice (slot `SELF_DAMAGE`): lose 2 at turn start, which retaliates again.
    let p = s.g.get_power(P, PowerId::InfernoPower).unwrap();
    s.g.power_mut(p).data[0] = 2;
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 77);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (12, 12));
}

#[test]
fn inferno_power_ignores_damage_on_the_enemy_turn() {
    let mut s = start("IN", &of(DEF, 5), &[], &[MonsterId::SingleAttackMoveMonster]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::InfernoPower, 6);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 79);
    assert_eq!(hp(&s, e), h);
}

#[test]
fn juggernaut_power_damages_a_random_enemy_on_block() {
    let mut s = start("JG", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::JuggernautPower, 5);
    let (h, c) = (hp(&s, e), counter(&s, Stream::CombatTargets));
    go(&mut s, DEF);
    assert_eq!(h - hp(&s, e), 5);
    assert_eq!(counter(&s, Stream::CombatTargets) - c, 1);
}

#[test]
fn juggling_power_copies_the_third_attack() {
    let mut s = start("JU", &of(STRIKE, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::JugglingPower, 1);
    go(&mut s, STRIKE);
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 3);
    go(&mut s, STRIKE);
    assert_eq!(hand_ids(&s), vec![STRIKE; 3], "two left plus the copy");
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 2, "only the third attack is copied");
    // The counter resets each turn.
    end_turns(&mut s, 1);
    let p = s.g.get_power(P, PowerId::JugglingPower).unwrap();
    assert_eq!(s.g.power(p).data[0], 0);
}

#[test]
fn juggling_power_counts_attacks_played_before_it_was_applied() {
    let mut s = start("JU", &of(STRIKE, 5), &[], &[DUMMY]);
    go(&mut s, STRIKE);
    go(&mut s, STRIKE);
    apply_power(&mut s, P, PowerId::JugglingPower, 2);
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 2 + 2, "two copies for amount 2");
}

#[test]
fn no_energy_gain_power_blocks_gains_this_turn() {
    let mut s = start("NE", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::NoEnergyGainPower, 1);
    s.with_cx(|cx| PlayerCmd::gain_energy(cx, PlayerId::P0, Dec::from_i32(2)));
    assert_eq!(en(&s), 20);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::NoEnergyGainPower));
    assert_eq!(en(&s), 3);
    s.with_cx(|cx| PlayerCmd::gain_energy(cx, PlayerId::P0, Dec::from_i32(2)));
    assert_eq!(en(&s), 5);
}

#[test]
fn one_two_punch_power_replays_attacks() {
    let mut s = mixed(CardId::Bash, 0);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::OneTwoPunchPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 5);
    assert_eq!(power(&s, P, PowerId::OneTwoPunchPower), 1);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 12);
    assert!(!s.g.has_power(P, PowerId::OneTwoPunchPower));
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 18);
}

#[test]
fn one_two_punch_power_expires_at_end_of_turn() {
    let mut s = mixed(CardId::Bash, 0);
    apply_power(&mut s, P, PowerId::OneTwoPunchPower, 2);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::OneTwoPunchPower));
}

#[test]
fn pyre_power_raises_max_energy() {
    let mut s = start("PY", &of(DEF, 5), &[], &[DUMMY]);
    assert_eq!(combat::max_energy(&s.g, PlayerId::P0), 3);
    apply_power(&mut s, P, PowerId::PyrePower, 1);
    assert_eq!(combat::max_energy(&s.g, PlayerId::P0), 4);
    end_turns(&mut s, 1);
    assert_eq!(en(&s), 4);
}

#[test]
fn rage_power_block_per_attack_this_turn() {
    let mut s = mixed(CardId::Bash, 0);
    apply_power(&mut s, P, PowerId::RagePower, 3);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 3);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 8);
    go(&mut s, STRIKE);
    assert_eq!(block(&s, P), 11);
    end_turns(&mut s, 1);
    assert!(!s.g.has_power(P, PowerId::RagePower));
}

#[test]
fn rupture_power_strength_on_hp_loss_outside_card_plays() {
    // Blocked: the per-card bookkeeping is not ported, see port/core_requests/ironclad.md.
    let mut s = start("RU", &of(DEF, 5), &[], &[MonsterId::SingleAttackMoveMonster]);
    apply_power(&mut s, P, PowerId::RupturePower, 1);
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
    // HP lost on the enemy turn does not count.
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 78);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 1);
}

#[test]
fn self_forming_clay_power_blocks_next_turn_then_leaves() {
    let mut s = start("SF", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::SelfFormingClayPower, 3);
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 3);
    assert!(!s.g.has_power(P, PowerId::SelfFormingClayPower));
}

#[test]
fn stampede_power_auto_plays_attacks_at_end_of_turn() {
    for amount in [1, 2] {
        let mut s = start("ST", &of(STRIKE, 5), &[], &[DUMMY]);
        let e = e0(&s);
        apply_power(&mut s, P, PowerId::StampedePower, amount);
        let (h, c) = (hp(&s, e), counter(&s, Stream::Shuffle));
        energy(&mut s, 0);
        end_turns(&mut s, 1);
        assert_eq!(h - hp(&s, e), 6 * amount);
        assert!(counter(&s, Stream::Shuffle) - c >= amount, "one Rng.Shuffle pick per auto-play");
    }
}

#[test]
fn stampede_power_with_no_attack_in_hand() {
    let mut s = start("ST", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::StampedePower, 1);
    let h = hp(&s, e);
    end_turns(&mut s, 1);
    assert_eq!(hp(&s, e), h);
}

#[test]
fn tank_power_doubles_damage_taken() {
    let mut s = start("TK", &of(DEF, 5), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::TankPower, 1);
    assert_eq!(modified_ten(&s, P, e), Dec::from_i32(20));
    assert_eq!(modified_ten(&s, e, P), Dec::from_i32(10));
    assert!(!s.g.has_power(P, PowerId::GuardedPower), "no teammates in single player");
}

#[test]
fn unmovable_power_doubles_the_first_block_each_turn() {
    // Blocked: the CardPlay comparison is approximated, see port/core_requests/ironclad.md.
    let mut s = start("UN", &of(DEF, 5), &[], &[DUMMY]);
    apply_power(&mut s, P, PowerId::UnmovablePower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 10);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 15);
    // Unpowered block (not a card or monster move) is never doubled.
    end_turns(&mut s, 1);
    gain_block(&mut s, 4);
    assert_eq!(block(&s, P), 4);
}

#[test]
fn vicious_power_draws_when_the_owner_applies_vulnerable() {
    let mut s = start("VI", &of(STRIKE, 10), &[], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, P, PowerId::ViciousPower, 1);
    apply_by_player(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
    // Not for other debuffs, and not when someone else applies it.
    apply_by_player(&mut s, e, PowerId::WeakPower, 1);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 6);
}

// ------------------------------------------------------------------ relics

#[test]
fn brimstone_strength_for_everyone_each_turn() {
    let mut s = start("BR", &of(DEF, 5), &[RelicId::Brimstone], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    assert_eq!(power(&s, P, PowerId::StrengthPower), 2);
    assert_eq!((power(&s, a, PowerId::StrengthPower), power(&s, b, PowerId::StrengthPower)), (1, 1));
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 4);
    assert_eq!((power(&s, a, PowerId::StrengthPower), power(&s, b, PowerId::StrengthPower)), (2, 2));
}

#[test]
fn charons_ashes_damages_all_enemies_on_exhaust() {
    let mut s = start("CA", &of(DEF, 5), &[RelicId::CharonsAshes], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    apply_power(&mut s, P, PowerId::StrengthPower, 5);
    exhaust_from_hand(&mut s, DEF);
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (3, 3), "unpowered: Strength does not apply");
}

#[test]
fn demon_tongue_heals_the_first_hp_loss_of_each_player_turn() {
    let mut s = start("DT", &of(DEF, 5), &[RelicId::DemonTongue], &[MonsterId::SingleAttackMoveMonster]);
    hurt(&mut s, 5);
    assert_eq!(player_hp(&s), 80);
    hurt(&mut s, 5);
    assert_eq!(player_hp(&s), 75);
    // The enemy's hit lands on its own turn: no heal, and it does not use up the trigger.
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), 74);
    hurt(&mut s, 3);
    assert_eq!(player_hp(&s), 74);
}

#[test]
fn paper_phrog_raises_the_vulnerable_multiplier() {
    let mut s = start("PP", &[(CardId::Bludgeon, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[RelicId::PaperPhrog], &[DUMMY]);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Bludgeon);
    assert_eq!(h - hp(&s, e), 56, "32 * 1.75");
}

#[test]
fn red_skull_strength_at_or_below_half_hp() {
    // Entering combat at 40/80.
    let mut s = game("RS", CharacterId::Ironclad, &of(DEF, 5), &[RelicId::RedSkull]);
    s.g.creatures[0].hp = 40;
    fight(&mut s, &[DUMMY]);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3);
    s.with_cx(|cx| CreatureCmd::heal(cx, P, Dec::ONE));
    assert_eq!(power(&s, P, PowerId::StrengthPower), 0);
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3);
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3, "applied once");
    // Entering at full HP: nothing until the threshold is crossed.
    let mut s = start("RS", &of(DEF, 5), &[RelicId::RedSkull], &[DUMMY]);
    assert!(!s.g.has_power(P, PowerId::StrengthPower));
    hurt(&mut s, 39);
    assert!(!s.g.has_power(P, PowerId::StrengthPower));
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3);
}

#[test]
fn ruined_helmet_doubles_the_first_strength_gain() {
    let mut s = start("RH", &of(DEF, 5), &[RelicId::RuinedHelmet], &[DUMMY]);
    let e = e0(&s);
    // Strength lost, or gained by someone else, neither triggers nor uses it up.
    apply_by_player(&mut s, P, PowerId::StrengthPower, -1);
    apply_by_player(&mut s, e, PowerId::StrengthPower, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), -1);
    assert_eq!(power(&s, e, PowerId::StrengthPower), 2);
    apply_by_player(&mut s, P, PowerId::StrengthPower, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 3);
    apply_by_player(&mut s, P, PowerId::StrengthPower, 2);
    assert_eq!(power(&s, P, PowerId::StrengthPower), 5);
}

#[test]
fn self_forming_clay_queues_block_per_hp_loss() {
    let mut s = start("SC", &of(DEF, 5), &[RelicId::SelfFormingClay], &[DUMMY]);
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::SelfFormingClayPower), 3);
    hurt(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::SelfFormingClayPower), 6);
    gain_block(&mut s, 5);
    s.with_cx(|cx| CreatureCmd::damage_one(cx, P, Dec::from_i32(3), ValueProp::MOVE, None, None).map(|_| ()));
    assert_eq!(power(&s, P, PowerId::SelfFormingClayPower), 6, "fully blocked");
    end_turns(&mut s, 1);
    assert_eq!(block(&s, P), 6);
}

// ------------------------------------------------------------------ potions

fn with_potion(potion: PotionId, deck: &[(CardId, u8)]) -> Sim {
    sts2::init();
    let mut spec = SandboxSpec::new("POT", CharacterId::Ironclad);
    spec.deck = Some(deck.to_vec());
    spec.relics = Some(Vec::new());
    spec.potions = vec![potion];
    let mut s = Sim::sandbox(&spec);
    fight(&mut s, &[DUMMY]);
    s
}

#[test]
fn blood_potion_heals_a_fifth_of_max_hp() {
    let mut s = with_potion(PotionId::BloodPotion, &of(DEF, 5));
    hurt(&mut s, 30);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(player_hp(&s), 50 + 16);
    assert!(s.g.players[0].potions[0].is_none());
}

#[test]
fn soldiers_stew_replays_every_strike() {
    let mut s = with_potion(PotionId::SoldiersStew, &[(STRIKE, 0), (STRIKE, 0), (CardId::Bash, 0), (DEF, 0), (DEF, 0)]);
    let e = e0(&s);
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    energy(&mut s, 10);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 12);
    go(&mut s, CardId::Bash);
    assert_eq!(h - hp(&s, e), 12 + 8, "Bash is not a Strike");
    let st = find(&s, PileType::Hand, STRIKE);
    assert_eq!(s.g.card(st).base_replay_count, 1);
}

#[test]
fn ashwater_exhausts_any_number_of_hand_cards() {
    // Blocked: the choice's source handle is a placeholder, see port/core_requests/ironclad.md.
    let mut s = with_potion(PotionId::Ashwater, &of(DEF, 5));
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max, req.cards.len()), (0, 5, 5));
    s.step(Action::Select { idx: 0 });
    s.step(Action::Select { idx: 2 });
    s.step(Action::Confirm);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(s.g.combat().pcs[0].exhaust.len(), 2);
    assert_eq!(s.g.combat().pcs[0].hand.len(), 3);
    // Picking nothing is allowed.
    let mut s = with_potion(PotionId::Ashwater, &of(DEF, 5));
    s.step(Action::UsePotion { slot: 0, target: Some(P) });
    s.step(Action::Confirm);
    assert!(s.g.combat().pcs[0].exhaust.is_empty());
}
