//! Co-op multiplayer: the owner filters restored in the `relics-combat` and `relics-run` packages.
//! Each test gives a relic to one player and checks that a teammate's turn, draw, cards, piles,
//! rewards and prices do not trigger it, while the owner's still do.

use sts2::core::dispatch as hook;
use sts2::core::prelude::{CardPileCmd, Dec};
use sts2::core::run::shop::ShopEntryInfo;
use sts2::core::state::PlayerId;
use sts2::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn spec(seed: &str, ch: CharacterId, deck: Vec<(CardId, u8)>, relics: Vec<RelicId>) -> SandboxSpec {
    let mut s = SandboxSpec::new(seed, ch);
    s.deck = Some(deck);
    s.relics = Some(relics);
    s
}

/// P0: Ironclad with `relics_a`, P1: Silent with `relics_b`, each with ten Strikes.
fn coop(seed: &str, relics_a: Vec<RelicId>, relics_b: Vec<RelicId>) -> Sim {
    sts2::init();
    let a = spec(seed, CharacterId::Ironclad, vec![(CardId::StrikeIronclad, 0); 10], relics_a);
    let b = spec(seed, CharacterId::Silent, vec![(CardId::StrikeSilent, 0); 10], relics_b);
    Sim::sandbox_coop(&[a, b])
}

fn fight(sim: &mut Sim) {
    sim.start_combat(SandboxCombat::Monsters(vec![MonsterId::BigDummy]));
}

/// `p` plays the first card of their hand at the first enemy.
fn play_first(sim: &mut Sim, p: PlayerId) {
    let enemy = sim.g.combat().enemies[0];
    let legal = sim.legal_actions_for(p).to_vec();
    let a = legal
        .into_iter()
        .find(|a| matches!(a, Action::PlayCard { hand: 0, target } if *target == Some(enemy)))
        .expect("the first card is playable at the enemy");
    sim.step_as(p, a);
}

// ------------------------------------------------------------- player-hook owner filters

#[test]
fn bag_of_preparation_draws_only_for_its_owner() {
    // `ModifyHandDraw`: `if (player != Owner) return count;`
    let mut sim = coop("MPRA1", vec![RelicId::BagOfPreparation], vec![]);
    fight(&mut sim);
    assert_eq!(sim.g.pc(P0).hand.len(), 7, "the owner draws 5 + 2");
    assert_eq!(sim.g.pc(P1).hand.len(), 5, "the teammate's draw is not modified");
}

#[test]
fn ring_of_the_drake_draws_only_for_its_owner() {
    let mut sim = coop("MPRA2", vec![], vec![RelicId::RingOfTheDrake]);
    fight(&mut sim);
    assert_eq!(sim.g.pc(P0).hand.len(), 5);
    assert!(sim.g.pc(P1).hand.len() > 5);
}

#[test]
fn bellows_upgrades_only_its_owners_hand() {
    // `AfterPlayerTurnStart`: `if (player != Owner) return;` and `PileType.Hand.GetPile(Owner)`.
    let mut sim = coop("MPRA3", vec![], vec![RelicId::Bellows]);
    fight(&mut sim);
    assert!(sim.g.pc(P0).hand.iter().all(|c| sim.g.card(*c).upgrade == 0), "the teammate's hand is untouched");
    assert!(sim.g.pc(P1).hand.iter().all(|c| sim.g.card(*c).upgrade == 1), "the owner's hand is upgraded once");
}

#[test]
fn blood_vial_heals_only_its_owner() {
    sts2::init();
    let mut a = spec("MPRA4", CharacterId::Ironclad, vec![(CardId::StrikeIronclad, 0); 10], vec![RelicId::BloodVial]);
    a.hp = Some(30);
    let mut b = spec("MPRA4", CharacterId::Silent, vec![(CardId::StrikeSilent, 0); 10], vec![]);
    b.hp = Some(30);
    let mut sim = Sim::sandbox_coop(&[a, b]);
    fight(&mut sim);
    assert_eq!(sim.g.creature(P0.creature()).hp, 32, "healed once, not once per player");
    assert_eq!(sim.g.creature(P1.creature()).hp, 30);
}

// ------------------------------------------------------------- card-owner filters

#[test]
fn kunai_counts_only_its_owners_attacks() {
    // `AfterCardPlayed`: `if (cardPlay.Card.Owner == Owner && ... Attack)`.
    let mut sim = coop("MPRA5", vec![RelicId::Kunai], vec![]);
    fight(&mut sim);
    for _ in 0..3 {
        play_first(&mut sim, P1);
    }
    assert!(!sim.g.has_power(P0.creature(), PowerId::DexterityPower), "a teammate's attacks do not count");
    for _ in 0..3 {
        play_first(&mut sim, P0);
    }
    assert_eq!(sim.g.power_amount(P0.creature(), PowerId::DexterityPower), 1, "the owner's third attack triggers");
    assert!(!sim.g.has_power(P1.creature(), PowerId::DexterityPower));
}

#[test]
fn strike_dummy_boosts_only_its_owners_strikes() {
    // `ModifyDamageAdditive`: `if (dealer != Owner.Creature && cardSource.Owner != Owner) return 0m;`
    let mut sim = coop("MPRA6", vec![RelicId::StrikeDummy], vec![]);
    fight(&mut sim);
    let enemy = sim.g.combat().enemies[0];
    let hp0 = sim.g.creature(enemy).hp;
    play_first(&mut sim, P1);
    let hp1 = sim.g.creature(enemy).hp;
    assert_eq!(hp0 - hp1, 6, "the teammate's Strike is not boosted");
    play_first(&mut sim, P0);
    assert_eq!(hp1 - sim.g.creature(enemy).hp, 9, "the owner's Strike gets +3");
}

#[test]
fn pen_nib_counts_only_its_owners_attacks() {
    // `BeforeCardPlayed`: `if (cardPlay.Card.Owner != Owner) return;`
    let mut sim = coop("MPRA7", vec![RelicId::PenNib], vec![]);
    fight(&mut sim);
    play_first(&mut sim, P1);
    play_first(&mut sim, P1);
    let me = sim.g.get_relic_of(P0, RelicId::PenNib).unwrap();
    assert_eq!(sim.g.relic(me).unwrap().state[0], 0, "the teammate's attacks are not counted");
    play_first(&mut sim, P0);
    assert_eq!(sim.g.relic(me).unwrap().state[0], 1);
}

// ------------------------------------------------------------- run-layer owner filters

#[test]
fn shop_relics_discount_only_their_owners_prices() {
    // `ModifyMerchantPrice`: `if (player != Owner) return originalPrice;`
    let sim = coop("MPRA8", vec![RelicId::MembershipCard], vec![RelicId::TheCourier]);
    let entry = ShopEntryInfo::Relic(RelicId::Anchor);
    let price = |p| hook::modify_merchant_price(&sim.g, p, &entry, Dec::from_i32(100)).trunc_i32();
    assert_eq!(price(P0), 50, "Membership Card halves only its owner's prices");
    assert_eq!(price(P1), 80, "The Courier discounts only its owner's prices");
    assert!(!hook::should_refill_merchant_entry(&sim.g, P0, &entry), "The Courier refills only its owner's shop");
    assert!(hook::should_refill_merchant_entry(&sim.g, P1, &entry));
}

#[test]
fn regal_pillow_heals_only_its_owner_at_rest_sites() {
    // `ModifyRestSiteHealAmount`: `if (creature.Player != Owner && creature.PetOwner != Owner) return amount;`
    let sim = coop("MPRA9", vec![], vec![RelicId::RegalPillow]);
    let heal = |c| hook::modify_rest_site_heal_amount(&sim.g, c, Dec::from_i32(10)).trunc_i32();
    assert_eq!(heal(P0.creature()), 10);
    assert_eq!(heal(P1.creature()), 25);
}

#[test]
fn eggs_upgrade_only_cards_added_to_their_owners_deck() {
    // `TryModifyCardBeingAddedToDeck`: `if (card.Owner != Owner) return false;`
    let mut sim = coop("MPRA10", vec![RelicId::MoltenEgg], vec![]);
    let added = |sim: &mut Sim, p: PlayerId| {
        sim.with_cx(|cx| {
            let c = sts2::core::run::create_card(cx.g, p, CardId::Bash);
            CardPileCmd::add_to(cx, c, PileType::Deck)?;
            Ok(())
        });
        *sim.g.player(p).deck.last().unwrap()
    };
    let theirs = added(&mut sim, P1);
    assert_eq!(sim.g.card(theirs).upgrade, 0, "a teammate's new attack is not upgraded");
    let mine = added(&mut sim, P0);
    assert_eq!(sim.g.card(mine).upgrade, 1, "the owner's new attack is upgraded");
}
