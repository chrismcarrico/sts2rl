//! Co-op content pass for the `necrobinder`, `regent` and `cards-shared` cards: the
//! multiplayer-only cards acting on a teammate, card-owner filters of card hooks, the owner
//! filter of a player hook, and Osty per player.

use sts2::core::prelude::{combat, hook, CardPileCmd, CardPilePosition, Dec, OstyCmd, RestOption};
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

fn spec(ch: CharacterId, deck: &[(CardId, u8)]) -> SandboxSpec {
    let mut s = SandboxSpec::new("MPCB", ch);
    s.deck = Some(deck.to_vec());
    s.relics = Some(Vec::new());
    s
}

fn defends(n: usize) -> Vec<(CardId, u8)> {
    vec![(DEF, 0); n]
}

/// Two players with the given decks (no relics) against one Big Dummy, 20 energy each.
fn coop(a: (CharacterId, &[(CardId, u8)]), b: (CharacterId, &[(CardId, u8)])) -> Sim {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[spec(a.0, a.1), spec(b.0, b.1)]);
    sim.start_combat(SandboxCombat::Monsters(vec![DUMMY]));
    sim.with_cx(|cx| {
        for p in [P0, P1] {
            cx.pc_mut(p).energy = 20;
        }
        Ok(())
    });
    sim
}

/// Five Defends each (Ironclad and Silent).
fn plain() -> Sim {
    coop((CharacterId::Ironclad, &defends(5)), (CharacterId::Silent, &defends(5)))
}

/// Generates `id` (upgraded `up` times) into `p`'s `pile`.
fn give_to(sim: &mut Sim, p: PlayerId, id: CardId, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, p, id);
        CardPileCmd::add_generated_card_to_combat(cx, c, pile, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

fn give(sim: &mut Sim, p: PlayerId, id: CardId) -> CardUid {
    give_to(sim, p, id, PileType::Hand)
}

fn play_as(sim: &mut Sim, p: PlayerId, card: CardUid, target: Option<CreatureId>) {
    let hand = sim.g.pc(p).hand.iter().position(|c| *c == card).expect("card in hand") as u8;
    sim.step_as(p, Action::PlayCard { hand, target });
}

fn enemy(sim: &Sim) -> CreatureId {
    sim.g.combat().enemies[0]
}

fn block(sim: &Sim, p: PlayerId) -> i32 {
    sim.g.creature(p.creature()).block
}

fn power(sim: &Sim, c: CreatureId, id: PowerId) -> i32 {
    sim.g.power_amount(c, id)
}

// ------------------------------------------------------------------ AnyAlly cards

#[test]
fn any_ally_cards_target_only_living_teammates() {
    let mut sim = plain();
    let lift = give(&mut sim, P0, CardId::Lift);
    let hand = sim.g.pc(P0).hand.iter().position(|c| *c == lift).unwrap() as u8;
    let targets: Vec<Option<CreatureId>> = sim
        .legal_actions_for(P0)
        .iter()
        .filter_map(|a| match a {
            Action::PlayCard { hand: h, target } if *h == hand => Some(*target),
            _ => None,
        })
        .collect();
    assert_eq!(targets, vec![Some(P1.creature())]);
}

#[test]
fn lift_gives_the_teammate_block() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::Lift);
    play_as(&mut sim, P0, c, Some(P1.creature()));
    assert_eq!(block(&sim, P1), 11);
    assert_eq!(block(&sim, P0), 0);
}

#[test]
fn believe_in_you_gives_the_teammate_energy() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::BelieveInYou);
    play_as(&mut sim, P0, c, Some(P1.creature()));
    assert_eq!(sim.g.pc(P1).energy, 22);
    assert_eq!(sim.g.pc(P0).energy, 20);
}

#[test]
fn coordinate_puts_its_power_on_the_teammate() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::Coordinate);
    play_as(&mut sim, P0, c, Some(P1.creature()));
    assert_eq!(power(&sim, P1.creature(), PowerId::CoordinatePower), 5);
    assert_eq!(power(&sim, P0.creature(), PowerId::CoordinatePower), 0);
}

#[test]
fn intercept_blocks_for_the_owner_and_covers_the_teammate() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::Intercept);
    play_as(&mut sim, P0, c, Some(P1.creature()));
    assert_eq!(block(&sim, P0), 9);
    assert_eq!(power(&sim, P1.creature(), PowerId::CoveredPower), 1);
}

#[test]
fn mimic_copies_the_teammates_block() {
    let mut sim = plain();
    sim.with_cx(|cx| {
        cx.creature_mut(P1.creature()).block = 7;
        Ok(())
    });
    let c = give(&mut sim, P0, CardId::Mimic);
    play_as(&mut sim, P0, c, Some(P1.creature()));
    assert_eq!(block(&sim, P0), 7);
    assert_eq!(block(&sim, P1), 7);
}

#[test]
fn largesse_gives_the_teammate_a_colorless_card() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::Largesse);
    let before = sim.g.pc(P1).hand.len();
    play_as(&mut sim, P0, c, Some(P1.creature()));
    let hand = &sim.g.pc(P1).hand;
    assert_eq!(hand.len(), before + 1);
    let new = *hand.last().unwrap();
    assert_eq!(sim.g.card(new).owner, P1);
    assert_eq!(sim.g.card(new).id.def().pool, Some(CardPoolId::ColorlessCardPool));
    assert_eq!(sim.g.pc(P0).hand.len(), 5);
}

// ------------------------------------------------------------------ AllAllies cards

#[test]
fn huddle_up_makes_every_player_draw() {
    let mut sim = plain();
    // Five more cards in each draw pile.
    for p in [P0, P1] {
        for _ in 0..5 {
            give_to(&mut sim, p, STRIKE, PileType::Draw);
        }
    }
    let c = give(&mut sim, P0, CardId::HuddleUp);
    play_as(&mut sim, P0, c, None);
    assert_eq!(sim.g.pc(P0).hand.len(), 7);
    assert_eq!(sim.g.pc(P1).hand.len(), 7);
}

#[test]
fn rally_gives_every_living_player_block() {
    let mut sim = plain();
    let c = give(&mut sim, P0, CardId::Rally);
    play_as(&mut sim, P0, c, None);
    assert_eq!(block(&sim, P0), 12);
    assert_eq!(block(&sim, P1), 12);
}

#[test]
fn rally_skips_a_dead_teammate() {
    let mut sim = plain();
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, P1.creature(), true));
    let c = give(&mut sim, P0, CardId::Rally);
    play_as(&mut sim, P0, c, None);
    assert_eq!(block(&sim, P0), 12);
    assert_eq!(block(&sim, P1), 0);
}

#[test]
fn glimpse_beyond_shuffles_souls_into_each_players_own_draw_pile() {
    let mut sim = coop((CharacterId::Necrobinder, &defends(5)), (CharacterId::Ironclad, &defends(5)));
    let c = give(&mut sim, P0, CardId::GlimpseBeyond);
    play_as(&mut sim, P0, c, None);
    for p in [P0, P1] {
        let souls: Vec<CardUid> = sim.g.pc(p).draw.iter().copied().filter(|u| sim.g.card(*u).id == CardId::Soul).collect();
        assert_eq!(souls.len(), 3, "{p:?}");
        assert!(souls.iter().all(|u| sim.g.card(*u).owner == p));
    }
}

#[test]
fn legion_of_bone_summons_each_players_own_osty() {
    let mut sim = coop((CharacterId::Necrobinder, &defends(5)), (CharacterId::Necrobinder, &defends(5)));
    let hp_of = |sim: &Sim, p: PlayerId| sim.g.osty_of(p).filter(|&o| sim.g.is_alive(o)).map_or(0, |o| sim.g.creature(o).max_hp);
    let (a, b) = (hp_of(&sim, P0), hp_of(&sim, P1));
    let c = give(&mut sim, P0, CardId::LegionOfBone);
    play_as(&mut sim, P0, c, None);
    assert_eq!(hp_of(&sim, P0), a + 6);
    assert_eq!(hp_of(&sim, P1), b + 6);
    assert_ne!(sim.g.osty_of(P0), sim.g.osty_of(P1));
}

#[test]
fn gang_up_counts_the_teammates_attacks_only() {
    let mut sim = plain();
    let e = enemy(&sim);
    let s0 = give(&mut sim, P0, STRIKE);
    play_as(&mut sim, P0, s0, Some(e));
    let s1 = give(&mut sim, P1, STRIKE);
    play_as(&mut sim, P1, s1, Some(e));
    let hp = sim.g.creature(e).hp;
    let c = give(&mut sim, P0, CardId::GangUp);
    play_as(&mut sim, P0, c, Some(e));
    // 5 + 5 per powered attack another creature of the owner's side landed on the target this turn.
    assert_eq!(hp - sim.g.creature(e).hp, 10);
}

#[test]
fn beacon_of_hope_and_hammer_time_put_their_power_on_the_owner() {
    let mut sim = coop((CharacterId::Regent, &defends(5)), (CharacterId::Ironclad, &defends(5)));
    let c = give(&mut sim, P0, CardId::BeaconOfHope);
    play_as(&mut sim, P0, c, None);
    let c = give(&mut sim, P0, CardId::HammerTime);
    play_as(&mut sim, P0, c, None);
    assert_eq!(power(&sim, P0.creature(), PowerId::BeaconOfHopePower), 1);
    assert_eq!(power(&sim, P0.creature(), PowerId::HammerTimePower), 1);
    assert_eq!(power(&sim, P1.creature(), PowerId::BeaconOfHopePower), 0);
}

#[test]
fn tag_team_and_knockdown_mark_the_enemy() {
    let mut sim = plain();
    let e = enemy(&sim);
    let c = give(&mut sim, P0, CardId::TagTeam);
    play_as(&mut sim, P0, c, Some(e));
    let c = give(&mut sim, P0, CardId::Knockdown);
    play_as(&mut sim, P0, c, Some(e));
    assert_eq!(power(&sim, e, PowerId::TagTeamPower), 1);
    assert_eq!(power(&sim, e, PowerId::KnockdownPower), 2);
}

// ------------------------------------------------------------------ card-owner filters

#[test]
fn normality_only_limits_its_owners_plays() {
    let mut sim = plain();
    give(&mut sim, P0, CardId::Normality);
    let e = enemy(&sim);
    // The teammate plays four cards: P0's Normality does not stop them.
    for _ in 0..4 {
        let s = give(&mut sim, P1, STRIKE);
        play_as(&mut sim, P1, s, Some(e));
    }
    let s = give(&mut sim, P1, STRIKE);
    let hand = sim.g.pc(P1).hand.iter().position(|c| *c == s).unwrap() as u8;
    assert!(sim.legal_actions_for(P1).iter().any(|a| matches!(a, Action::PlayCard { hand: h, .. } if *h == hand)));
    // Three of the owner's own plays do.
    for _ in 0..3 {
        let s = give(&mut sim, P0, STRIKE);
        play_as(&mut sim, P0, s, Some(e));
    }
    let s = give(&mut sim, P0, STRIKE);
    let hand = sim.g.pc(P0).hand.iter().position(|c| *c == s).unwrap() as u8;
    assert!(!sim.legal_actions_for(P0).iter().any(|a| matches!(a, Action::PlayCard { hand: h, .. } if *h == hand)));
}

#[test]
fn right_hand_hand_returns_only_for_its_owners_plays() {
    let mut sim = coop((CharacterId::Necrobinder, &defends(5)), (CharacterId::Ironclad, &defends(5)));
    let rhh = give_to(&mut sim, P0, CardId::RightHandHand, PileType::Discard);
    let e = enemy(&sim);
    // The teammate spends 2 energy on one card: P0's Right Hand Hand stays put.
    let bash = give(&mut sim, P1, CardId::Bash);
    play_as(&mut sim, P1, bash, Some(e));
    assert_eq!(sim.g.card(rhh).pile, PileType::Discard);
    // Its owner does: it comes back.
    let bash = give(&mut sim, P0, CardId::Bash);
    play_as(&mut sim, P0, bash, Some(e));
    assert_eq!(sim.g.card(rhh).pile, PileType::Hand);
}

// ------------------------------------------------------------------ player hook owner filter

#[test]
fn byrdonis_egg_offers_hatch_only_to_its_owner() {
    sts2::init();
    let mut sim = Sim::sandbox_coop(&[spec(CharacterId::Ironclad, &[(CardId::ByrdonisEgg, 0)]), spec(CharacterId::Silent, &defends(1))]);
    let options = |sim: &mut Sim, p: PlayerId| {
        sim.with_cx(|cx| {
            let mut options = Vec::new();
            hook::modify_rest_site_options(cx, p, &mut options)?;
            Ok(options)
        })
    };
    assert!(options(&mut sim, P0).contains(&RestOption::Hatch));
    assert!(!options(&mut sim, P1).contains(&RestOption::Hatch));
}

// ------------------------------------------------------------------ Osty per player

#[test]
fn osty_cards_use_their_owners_osty() {
    let mut sim = coop((CharacterId::Necrobinder, &defends(5)), (CharacterId::Necrobinder, &defends(5)));
    sim.with_cx(|cx| {
        for p in [P0, P1] {
            if !cx.is_osty_alive_of(p) {
                OstyCmd::summon(cx, p, Dec::from_i32(5), None)?;
            }
        }
        Ok(())
    });
    // P0's Osty dies: P0's High Five is unplayable, P1's is not.
    let o0 = sim.g.osty_of(P0).unwrap();
    sim.with_cx(|cx| sts2::core::cmd::creature::kill(cx, o0, true));
    assert!(sim.g.is_osty_alive_of(P1));
    let h0 = give(&mut sim, P0, CardId::HighFive);
    let h1 = give(&mut sim, P1, CardId::HighFive);
    let playable = |sim: &mut Sim, p: PlayerId, c: CardUid| {
        let hand = sim.g.pc(p).hand.iter().position(|x| *x == c).unwrap() as u8;
        sim.legal_actions_for(p).iter().any(|a| matches!(a, Action::PlayCard { hand: h, .. } if *h == hand))
    };
    assert!(!playable(&mut sim, P0, h0));
    assert!(playable(&mut sim, P1, h1));
    // P1's Osty attacks (Poke): the damage comes from P1's Osty.
    let e = enemy(&sim);
    let hp = sim.g.creature(e).hp;
    let poke = give(&mut sim, P1, CardId::Poke);
    play_as(&mut sim, P1, poke, Some(e));
    assert!(sim.g.creature(e).hp < hp);
}
