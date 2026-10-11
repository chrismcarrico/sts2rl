//! Package `cards-shared`: colorless, curse, status, token, event, quest and ancient cards, plus the
//! powers only they use. Expected numbers are taken from the C# embedded in each ported file.
mod common;
use common::*;
#[allow(unused_imports)]
use sts2::core::prelude::{card, combat, hook, vars, CardCmd, CardFactory, CardPileCmd, CreatureCmd, Dec, ForgeCmd, PlayerCmd, PowerCmd, RestOption};
use sts2::*;

const P: CreatureId = CreatureId::PLAYER;
const DUMMY: MonsterId = MonsterId::BigDummy;
const DEF: CardId = CardId::DefendIronclad;
const STRIKE: CardId = CardId::StrikeIronclad;

// ------------------------------------------------------------------ helpers

fn energy(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| {
        cx.combat_mut().energy = n;
        Ok(())
    });
}

fn en(sim: &Sim) -> i32 {
    sim.g.combat().energy
}

/// A fight with 20 energy on turn 1 (so costs never get in the way).
fn start_as(ch: CharacterId, seed: &str, deck: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    let mut s = game(seed, ch, deck, &[]);
    fight(&mut s, monsters);
    energy(&mut s, 20);
    s
}

fn start(seed: &str, deck: &[(CardId, u8)], monsters: &[MonsterId]) -> Sim {
    start_as(CharacterId::Ironclad, seed, deck, monsters)
}

/// `card` plus four Defends in hand against one Big Dummy.
fn solo(c: CardId, up: u8) -> Sim {
    start("CS", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[DUMMY])
}

/// `card` plus four Defends in hand against two Big Dummies.
fn duo(c: CardId, up: u8) -> Sim {
    start("CS", &[(c, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[DUMMY, DUMMY])
}

/// `card` plus two Strikes and two Defends.
fn mixed(c: CardId, up: u8) -> Sim {
    start("CS", &[(c, up), (STRIKE, 0), (STRIKE, 0), (DEF, 0), (DEF, 0)], &[DUMMY])
}

fn e0(sim: &Sim) -> CreatureId {
    enemy(sim, 0)
}

fn find(sim: &Sim, pile: PileType, id: CardId) -> CardUid {
    sim.g.combat().pile(pile).iter().copied().find(|c| sim.g.card(*c).id == id).unwrap_or_else(|| panic!("{id:?} not in {pile:?}"))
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
        let c = combat::create_card(cx.g, id);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        CardPileCmd::add_generated_card_to_combat(cx, c, PileType::Hand, true, CardPilePosition::Bottom)?;
        Ok(c)
    })
}

/// Puts a fresh card on top of a pile without the "generated" hooks.
fn put(sim: &mut Sim, id: CardId, pile: PileType) -> CardUid {
    sim.with_cx(|cx| {
        let c = combat::create_card(cx.g, id);
        CardPileCmd::add(cx, c, pile, CardPilePosition::Top, None)?;
        Ok(c)
    })
}

fn apply_by_player(sim: &mut Sim, target: CreatureId, id: PowerId, amount: i32) {
    sim.with_cx(|cx| PowerCmd::apply(cx, id, target, Dec::from_i32(amount), Some(P), None).map(|_| ()));
}

fn gain_block(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(n), ValueProp::UNPOWERED, None).map(|_| ()));
}

fn draw(sim: &mut Sim, n: i32) {
    sim.with_cx(|cx| CardPileCmd::draw(cx, Dec::from_i32(n), false).map(|_| ()));
}

/// Damage dealt to the first Big Dummy by playing `c` from a `solo` hand.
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

/// Plays a specific card from the hand.
fn play_uid(sim: &mut Sim, c: CardUid, target: Option<CreatureId>) {
    let hand = sim.g.combat().hand.iter().position(|x| *x == c).expect("card in hand") as u8;
    sim.step(Action::PlayCard { hand, target });
}

fn cost(sim: &Sim, c: CardUid) -> i32 {
    card::cost(&sim.g, c)
}

fn count_in(sim: &Sim, pile: PileType, id: CardId) -> usize {
    pile_ids(sim, pile).iter().filter(|c| **c == id).count()
}

fn has_kw(sim: &Sim, c: CardUid, k: Keywords) -> bool {
    card::has_keyword(&sim.g, c, k)
}

/// Keywords of `c` at an upgrade level, read from a live copy in hand.
fn kws(c: CardId, up: u8) -> Keywords {
    let s = solo(c, up);
    card::keywords(&s.g, find(&s, PileType::Hand, c))
}

fn colorless() -> Vec<CardId> {
    CardFactory::unlocked_cards(CardPoolId::ColorlessCardPool)
}

/// Whether the first copy of `id` in hand can be played right now.
fn playable(sim: &Sim, id: CardId) -> bool {
    card::can_play(&sim.g, find(sim, PileType::Hand, id))
}

/// The player's HP lost over one end of turn against a Big Dummy with `c` in hand.
fn turn_end_loss(c: CardId, block_first: i32) -> i32 {
    let mut s = solo(c, 0);
    if block_first > 0 {
        gain_block(&mut s, block_first);
    }
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    h - player_hp(&s)
}

fn upgrade_cost_delta(c: CardId) -> i32 {
    let (a, b) = (solo(c, 0), solo(c, 1));
    cost(&b, find(&b, PileType::Hand, c)) - cost(&a, find(&a, PileType::Hand, c))
}

fn rng_counter(sim: &Sim, s: Stream) -> i32 {
    sim.g.rngs[s as usize].counter()
}

// ------------------------------------------------------------------ keyword-only cards

#[test]
fn keyword_only_curses_and_statuses() {
    use Keywords as K;
    let table = [
        (CardId::AscendersBane, K::ETERNAL | K::UNPLAYABLE | K::ETHEREAL),
        (CardId::Clumsy, K::UNPLAYABLE | K::ETHEREAL),
        (CardId::CurseOfTheBell, K::ETERNAL | K::UNPLAYABLE),
        (CardId::Dazed, K::ETHEREAL | K::UNPLAYABLE),
        (CardId::Folly, K::UNPLAYABLE | K::ETERNAL | K::INNATE | K::ETHEREAL),
        (CardId::Greed, K::ETERNAL | K::UNPLAYABLE),
        (CardId::Injury, K::UNPLAYABLE),
        (CardId::PoorSleep, K::UNPLAYABLE | K::RETAIN),
        (CardId::Soot, K::UNPLAYABLE),
        (CardId::Wound, K::UNPLAYABLE),
        (CardId::Writhe, K::INNATE | K::UNPLAYABLE),
    ];
    for (id, kw) in table {
        assert_eq!(kws(id, 0), kw, "{id:?}");
        assert_eq!(id.def().max_upgrade, 0, "{id:?}");
        let mut s = solo(id, 0);
        assert!(!playable(&s, id), "{id:?} is unplayable");
        let h = player_hp(&s);
        end_turns(&mut s, 1);
        assert_eq!(player_hp(&s), h, "{id:?} does nothing at the end of the turn");
        // Ethereal ones exhaust, Retain ones stay, the rest are discarded and redrawn.
        let u = s.g.combat().all_cards.iter().copied().find(|c| s.g.card(*c).id == id).unwrap();
        let pile = s.g.card(u).pile;
        if kw.contains(K::ETHEREAL) {
            assert_eq!(pile, PileType::Exhaust, "{id:?}");
        } else {
            assert_eq!(pile, PileType::Hand, "{id:?}");
        }
    }
}

#[test]
fn spore_mind_and_debris_only_exhaust() {
    for id in [CardId::SporeMind, CardId::Debris] {
        assert_eq!(kws(id, 0), Keywords::EXHAUST);
        assert_eq!(id.def().max_upgrade, 0);
        let mut s = solo(id, 0);
        let (h, e) = (player_hp(&s), e0(&s));
        let eh = hp(&s, e);
        go(&mut s, id);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![id]);
        assert_eq!((player_hp(&s), hp(&s, e), block(&s, P), s.g.combat().hand.len()), (h, eh, 0, 4));
    }
}

#[test]
fn multiplayer_only_cards_are_not_obtainable() {
    let mp = [
        CardId::BeaconOfHope, CardId::BelieveInYou, CardId::Coordinate, CardId::GangUp, CardId::HuddleUp, CardId::Intercept,
        CardId::Knockdown, CardId::Lift, CardId::Mimic, CardId::Rally, CardId::TagTeam,
    ];
    let pool = colorless();
    for id in mp {
        assert_eq!(id.def().mp, MpConstraint::MultiplayerOnly, "{id:?}");
        assert!(!pool.contains(&id), "{id:?}");
    }
    // The canonical numbers are still in the tables.
    assert_eq!(CardId::BelieveInYou.def().vars[0].base, Dec::from_i32(2));
    assert_eq!(CardId::Coordinate.def().vars[0].base, Dec::from_i32(5));
    assert_eq!(CardId::Lift.def().vars[0].base, Dec::from_i32(11));
    assert_eq!(CardId::Rally.def().vars[0].base, Dec::from_i32(12));
    assert_eq!(CardId::Intercept.def().vars[0].base, Dec::from_i32(9));
    assert_eq!(CardId::HuddleUp.def().vars[0].base, Dec::from_i32(2));
}

#[test]
fn multiplayer_only_cards_played_alone() {
    // Ported literally; forced into the hand they act on the only player there is.
    let s = played(CardId::BeaconOfHope, 0);
    assert_eq!(power(&s, P, PowerId::BeaconOfHopePower), 1);
    let s = played(CardId::Rally, 0);
    assert_eq!(block(&s, P), 12);
    assert_eq!(block(&played(CardId::Rally, 1), P), 17);
    let s = played(CardId::HuddleUp, 0);
    assert_eq!(s.g.combat().hand.len(), 4, "nothing to draw from an empty draw pile");
    let mut s = solo(CardId::HuddleUp, 1);
    for _ in 0..4 {
        put(&mut s, STRIKE, PileType::Draw);
    }
    go(&mut s, CardId::HuddleUp);
    assert_eq!(count_in(&s, PileType::Hand, STRIKE), 3);
    // Knockdown / TagTeam: an attack plus a power on the target.
    let mut s = solo(CardId::Knockdown, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    play(&mut s, CardId::Knockdown, Some(e));
    assert_eq!((h - hp(&s, e), power(&s, e, PowerId::KnockdownPower)), (10, 2));
    let mut s = solo(CardId::Knockdown, 1);
    let e = e0(&s);
    let h = hp(&s, e);
    play(&mut s, CardId::Knockdown, Some(e));
    assert_eq!((h - hp(&s, e), power(&s, e, PowerId::KnockdownPower)), (14, 3));
    for (up, dmg) in [(0, 11), (1, 15)] {
        let mut s = solo(CardId::TagTeam, up);
        let e = e0(&s);
        let h = hp(&s, e);
        play(&mut s, CardId::TagTeam, Some(e));
        assert_eq!((h - hp(&s, e), power(&s, e, PowerId::TagTeamPower)), (dmg, 1));
    }
    // GangUp: 5 + 5 per powered hit on the target by another ally this turn (none alone).
    let mut s = solo(CardId::GangUp, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    play(&mut s, CardId::GangUp, Some(e));
    assert_eq!(h - hp(&s, e), 5);
}

// ------------------------------------------------------------------ cards: A..F

#[test]
fn alchemize_procures_a_random_potion() {
    let mut s = solo(CardId::Alchemize, 0);
    assert_eq!(s.g.player.potions.iter().flatten().count(), 0);
    let before = rng_counter(&s, Stream::CombatPotionGeneration);
    go(&mut s, CardId::Alchemize);
    let got: Vec<PotionId> = s.g.player.potions.iter().flatten().map(|p| p.id).collect();
    assert_eq!(got.len(), 1);
    assert!(got[0].def().gen_in_combat);
    // One rarity roll and one pick.
    assert_eq!(rng_counter(&s, Stream::CombatPotionGeneration) - before, 2);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Alchemize]);
    assert_eq!(upgrade_cost_delta(CardId::Alchemize), -1);
    assert!(!CardId::Alchemize.def().gen_in_combat);
}

#[test]
fn anointed_moves_rares_from_draw_to_hand() {
    let mut s = solo(CardId::Anointed, 0);
    for id in [CardId::Barricade, STRIKE, CardId::DemonForm, DEF, CardId::Impervious] {
        assert_eq!(id.def().rarity == CardRarity::Rare, !matches!(id, STRIKE | DEF));
        put(&mut s, id, PileType::Draw);
    }
    go(&mut s, CardId::Anointed);
    let mut hand = hand_ids(&s);
    hand.retain(|c| *c != DEF);
    hand.sort();
    assert_eq!(hand, vec![CardId::Barricade, CardId::DemonForm, CardId::Impervious]);
    assert_eq!(pile_ids(&s, PileType::Draw).len(), 2);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Anointed]);
    assert_eq!(kws(CardId::Anointed, 0), Keywords::EXHAUST);
    assert_eq!(kws(CardId::Anointed, 1), Keywords::EXHAUST | Keywords::RETAIN);
}

#[test]
fn anointed_is_limited_by_hand_space() {
    let mut s = solo(CardId::Anointed, 0);
    for _ in 0..4 {
        give(&mut s, STRIKE, 0);
    }
    assert_eq!(s.g.combat().hand.len(), 9);
    for id in [CardId::Barricade, CardId::DemonForm, CardId::Impervious] {
        put(&mut s, id, PileType::Draw);
    }
    go(&mut s, CardId::Anointed);
    // 8 cards left in hand: room for 2 of the 3 rares.
    assert_eq!(s.g.combat().hand.len(), 10);
    assert_eq!(pile_ids(&s, PileType::Draw).len(), 1);
}

#[test]
fn apotheosis_upgrades_everything_else() {
    let mut s = mixed(CardId::Apotheosis, 0);
    let d = put(&mut s, CardId::Bash, PileType::Draw);
    let x = put(&mut s, CardId::Anger, PileType::Discard);
    let ex = put(&mut s, CardId::Inflame, PileType::Exhaust);
    let me = find(&s, PileType::Hand, CardId::Apotheosis);
    go(&mut s, CardId::Apotheosis);
    for c in s.g.combat().all_cards.clone() {
        if c == me {
            assert!(!s.g.card(c).is_upgraded());
        } else {
            assert!(s.g.card(c).is_upgraded(), "{:?}", s.g.card(c).id);
        }
    }
    assert!(s.g.card(d).is_upgraded() && s.g.card(x).is_upgraded() && s.g.card(ex).is_upgraded());
    assert_eq!(kws(CardId::Apotheosis, 0), Keywords::EXHAUST | Keywords::INNATE);
    assert_eq!(upgrade_cost_delta(CardId::Apotheosis), -1);
}

#[test]
fn apparition_gives_intangible() {
    let s = played(CardId::Apparition, 0);
    assert_eq!(power(&s, P, PowerId::IntangiblePower), 1);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Apparition]);
    assert_eq!(kws(CardId::Apparition, 0), Keywords::ETHEREAL | Keywords::EXHAUST);
    assert_eq!(kws(CardId::Apparition, 1), Keywords::EXHAUST);
}

#[test]
fn automation_gives_energy_every_ten_draws() {
    let mut s = played(CardId::Automation, 0);
    assert_eq!(power(&s, P, PowerId::AutomationPower), 1);
    let p = s.g.get_power(P, PowerId::AutomationPower).unwrap();
    let shown = |s: &Sim| sts2::core::registry::power_b(PowerId::AutomationPower).display_amount(&s.g, p);
    assert_eq!(shown(&s), 10);
    for _ in 0..12 {
        put(&mut s, STRIKE, PileType::Draw);
    }
    let e = en(&s);
    // Keep the hand from filling up: draw one, discard it again.
    for i in 1..=12 {
        draw(&mut s, 1);
        let c = *s.g.combat().hand.last().unwrap();
        s.with_cx(|cx| CardCmd::discard(cx, c));
        let expect = if i >= 10 { e + 1 } else { e };
        assert_eq!(en(&s), expect, "after {i} draws");
        assert_eq!(shown(&s), if i < 10 { 10 - i } else { 20 - i });
    }
    assert_eq!(upgrade_cost_delta(CardId::Automation), -1);
}

#[test]
fn automation_instances_count_separately() {
    let mut s = start("CS", &[(CardId::Automation, 0), (CardId::Automation, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
    go(&mut s, CardId::Automation);
    for _ in 0..10 {
        put(&mut s, STRIKE, PileType::Draw);
    }
    draw(&mut s, 5);
    go(&mut s, CardId::Automation);
    assert_eq!(s.g.get_power_instances(P, PowerId::AutomationPower).len(), 2, "Instanced");
    let e = en(&s);
    for c in s.g.combat().hand.clone() {
        s.with_cx(|cx| CardCmd::discard(cx, c));
    }
    draw(&mut s, 5);
    assert_eq!(en(&s), e + 1, "only the first instance has seen ten draws");
}

#[test]
fn bad_luck_and_beckon_lose_hp_through_block() {
    assert_eq!(turn_end_loss(CardId::BadLuck, 0), 13);
    assert_eq!(turn_end_loss(CardId::BadLuck, 50), 13, "unblockable");
    assert_eq!(turn_end_loss(CardId::Beckon, 0), 6);
    assert_eq!(turn_end_loss(CardId::Beckon, 50), 6, "unblockable");
    assert_eq!(kws(CardId::BadLuck, 0), Keywords::ETERNAL | Keywords::UNPLAYABLE);
    assert_eq!(kws(CardId::Beckon, 0), Keywords::empty());
    // Unpowered: Vulnerable on the player does not increase it.
    let mut s = solo(CardId::BadLuck, 0);
    apply_power(&mut s, P, PowerId::VulnerablePower, 3);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(h - player_hp(&s), 13);
}

#[test]
fn burn_decay_infection_toxic_wither_deal_blockable_damage() {
    for (id, dmg) in [(CardId::Burn, 2), (CardId::Decay, 2), (CardId::Infection, 3), (CardId::Toxic, 5), (CardId::Wither, 3)] {
        assert_eq!(turn_end_loss(id, 0), dmg, "{id:?}");
        assert_eq!(turn_end_loss(id, 50), 0, "{id:?} is blockable");
        let mut s = solo(id, 0);
        apply_power(&mut s, P, PowerId::VulnerablePower, 3);
        let h = player_hp(&s);
        end_turns(&mut s, 1);
        assert_eq!(h - player_hp(&s), dmg, "{id:?} is unpowered");
        assert_eq!(id.def().max_upgrade, 0);
    }
    assert_eq!(kws(CardId::Burn, 0), Keywords::UNPLAYABLE);
    assert_eq!(kws(CardId::Decay, 0), Keywords::UNPLAYABLE);
    assert_eq!(kws(CardId::Infection, 0), Keywords::UNPLAYABLE);
    assert_eq!(kws(CardId::Wither, 0), Keywords::UNPLAYABLE);
    // Toxic can be played: it only exhausts.
    assert_eq!(kws(CardId::Toxic, 0), Keywords::EXHAUST);
    let mut s = solo(CardId::Toxic, 0);
    let h = player_hp(&s);
    go(&mut s, CardId::Toxic);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Toxic]);
    end_turns(&mut s, 1);
    assert_eq!(player_hp(&s), h);
}

#[test]
fn wither_fake_upgrade_adds_three_damage() {
    let mut s = solo(CardId::Wither, 0);
    let u = find(&s, PileType::Hand, CardId::Wither);
    sts2_content_cards_shared::wither::fake_upgrade(&mut s.g, u);
    sts2_content_cards_shared::wither::fake_upgrade(&mut s.g, u);
    assert_eq!(s.g.card(u).state[sts2_content_cards_shared::wither::FAKE_UPGRADE_LEVEL], 2);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(h - player_hp(&s), 9);
}

#[test]
fn beat_down_plays_attacks_from_the_discard_pile() {
    for (up, n) in [(0u8, 3i32), (1, 4)] {
        let mut s = start("CS", &[(CardId::BeatDown, up), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
        for _ in 0..5 {
            put(&mut s, STRIKE, PileType::Discard);
        }
        put(&mut s, DEF, PileType::Discard);
        put(&mut s, CardId::Wound, PileType::Discard);
        let e = e0(&s);
        let h = hp(&s, e);
        let (shuffle, targets) = (rng_counter(&s, Stream::Shuffle), rng_counter(&s, Stream::CombatTargets));
        go(&mut s, CardId::BeatDown);
        assert_eq!(h - hp(&s, e), 6 * n);
        // All five strikes are back in the discard pile (auto-played ones included), nothing else was touched.
        assert_eq!(count_in(&s, PileType::Discard, STRIKE), 5);
        assert_eq!(count_in(&s, PileType::Discard, CardId::Wound), 1);
        assert_eq!(en(&s), 20 - CardId::BeatDown.def().cost as i32, "auto-played cards are free");
        // StableShuffle of the 5 attacks, then one target roll per card.
        assert!(rng_counter(&s, Stream::Shuffle) > shuffle);
        assert_eq!(rng_counter(&s, Stream::CombatTargets) - targets, n);
    }
}

#[test]
fn beat_down_with_no_attacks_does_nothing() {
    let mut s = solo(CardId::BeatDown, 0);
    put(&mut s, DEF, PileType::Discard);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::BeatDown);
    assert_eq!(hp(&s, e), h);
    assert_eq!(block(&s, P), 0);
}

#[test]
fn bolas_and_thrumming_hatchet_return_next_turn() {
    for (id, dmg, up_dmg) in [(CardId::Bolas, 3, 4), (CardId::ThrummingHatchet, 11, 14)] {
        assert_eq!(dealt(id, 0), dmg);
        assert_eq!(dealt(id, 1), up_dmg);
        let deck: Vec<(CardId, u8)> = (0..12).map(|_| (DEF, 0)).collect();
        let mut s = start("CS", &deck, &[DUMMY]);
        let u = give(&mut s, id, 0);
        go(&mut s, id);
        assert_eq!(s.g.card(u).pile, PileType::Discard);
        end_turns(&mut s, 1);
        assert_eq!(s.g.card(u).pile, PileType::Hand, "{id:?} comes back before the hand is drawn");
        assert_eq!(s.g.combat().hand.len(), 6);
        // Not played this turn: it does not come back again.
        end_turns(&mut s, 1);
        assert_ne!(s.g.card(u).pile, PileType::Hand);
        assert_eq!(s.g.combat().hand.len(), 5);
    }
}

#[test]
fn brightest_flame() {
    for (up, n) in [(0u8, 2i32), (1, 3)] {
        let mut s = solo(CardId::BrightestFlame, up);
        for _ in 0..4 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        let (max, h) = (s.g.creature(P).max_hp, player_hp(&s));
        go(&mut s, CardId::BrightestFlame);
        assert_eq!(en(&s), 20 - CardId::BrightestFlame.def().cost as i32 + n);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE) as i32, n);
        assert_eq!(s.g.creature(P).max_hp, max - 1);
        assert_eq!(player_hp(&s), h.min(max - 1));
    }
}

#[test]
fn simple_attacks() {
    for (id, a, b) in [
        (CardId::ByrdSwoop, 14, 18),
        (CardId::GiantRock, 16, 20),
        (CardId::MinionDiveBomb, 13, 16),
        (CardId::UltimateStrike, 14, 20),
        (CardId::Shiv, 4, 6),
        (CardId::Peck, 6, 8),
        (CardId::Maul, 10, 12),
        (CardId::Clash, 14, 18),
    ] {
        // Clash needs an all-attack hand.
        let run = |up: u8| {
            let mut s = start("CS", &[(id, up), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[DUMMY]);
            let e = e0(&s);
            let h = hp(&s, e);
            go(&mut s, id);
            h - hp(&s, e)
        };
        assert_eq!((run(0), run(1)), (a, b), "{id:?}");
    }
    // A fractional case: Vulnerable on the target, Weak on the attacker (14 * 1.5 * 0.75 = 15.75 -> 15).
    let mut s = solo(CardId::ByrdSwoop, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::ByrdSwoop);
    assert_eq!(h - hp(&s, e), 15);
    assert_eq!(kws(CardId::MinionDiveBomb, 0), Keywords::EXHAUST);
    assert!(CardId::MinionDiveBomb.def().tags.contains(Tags::MINION));
    assert!(CardId::UltimateStrike.def().tags.contains(Tags::STRIKE));
}

#[test]
fn byrdonis_egg_adds_the_hatch_rest_option() {
    let mut s = game("CS", CharacterId::Ironclad, &[(CardId::ByrdonisEgg, 0), (STRIKE, 0)], &[]);
    let opts = s.with_cx(|cx| {
        let mut o = vec![RestOption::Heal];
        let mods = hook::modify_rest_site_options(cx, &mut o)?;
        assert_eq!(mods.len(), 1);
        Ok(o)
    });
    assert_eq!(opts, vec![RestOption::Heal, RestOption::Hatch]);
    // Without the egg nothing is added.
    let mut s = game("CS", CharacterId::Ironclad, &[(STRIKE, 0)], &[]);
    let opts = s.with_cx(|cx| {
        let mut o = vec![RestOption::Heal];
        hook::modify_rest_site_options(cx, &mut o)?;
        Ok(o)
    });
    assert_eq!(opts, vec![RestOption::Heal]);
    assert_eq!(CardId::ByrdonisEgg.def().keywords, Keywords::UNPLAYABLE);
}

#[test]
fn calamity_adds_a_random_attack_after_each_attack() {
    let mut s = mixed(CardId::Calamity, 0);
    go(&mut s, CardId::Calamity);
    assert_eq!(power(&s, P, PowerId::CalamityPower), 1);
    let before = s.g.combat().hand.len();
    go(&mut s, DEF);
    assert_eq!(s.g.combat().hand.len(), before - 1, "skills add nothing");
    let c0 = rng_counter(&s, Stream::CombatCardGeneration);
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().hand.len(), before - 1, "one attack out, one in");
    let new = *s.g.combat().hand.last().unwrap();
    assert_eq!(s.g.card(new).ty(), CardType::Attack);
    assert_eq!(s.g.card(new).def().pool, Some(CardPoolId::IroncladCardPool));
    assert_eq!(rng_counter(&s, Stream::CombatCardGeneration) - c0, 1);
    // Stacked: two cards per attack.
    apply_by_player(&mut s, P, PowerId::CalamityPower, 1);
    let before = s.g.combat().hand.len();
    go(&mut s, STRIKE);
    assert_eq!(s.g.combat().hand.len(), before + 1);
    assert_eq!(upgrade_cost_delta(CardId::Calamity), -1);
}

#[test]
fn simple_self_powers() {
    for (id, pw, a, b) in [
        (CardId::Caltrops, PowerId::ThornsPower, 3, 5),
        (CardId::EternalArmor, PowerId::PlatingPower, 9, 12),
        (CardId::Fasten, PowerId::FastenPower, 4, 6),
        (CardId::FeedingFrenzy, PowerId::FeedingFrenzyPower, 5, 7),
        (CardId::Entropy, PowerId::EntropyPower, 1, 1),
        (CardId::HelloWorld, PowerId::HelloWorldPower, 1, 1),
        (CardId::Mayhem, PowerId::MayhemPower, 1, 1),
        (CardId::Nostalgia, PowerId::NostalgiaPower, 1, 1),
        (CardId::Outmaneuver, PowerId::EnergyNextTurnPower, 2, 3),
        (CardId::Panache, PowerId::PanachePower, 10, 14),
        (CardId::PrepTime, PowerId::PrepTimePower, 4, 6),
        (CardId::RollingBoulder, PowerId::RollingBoulderPower, 5, 10),
        (CardId::Stratagem, PowerId::StratagemPower, 1, 1),
        (CardId::Automation, PowerId::AutomationPower, 1, 1),
        (CardId::Calamity, PowerId::CalamityPower, 1, 1),
    ] {
        assert_eq!(power(&played(id, 0), P, pw), a, "{id:?}");
        assert_eq!(power(&played(id, 1), P, pw), b, "{id:?}+");
    }
    for (id, delta) in [(CardId::Mayhem, -1), (CardId::Nostalgia, -1), (CardId::Stratagem, -1)] {
        assert_eq!(upgrade_cost_delta(id), delta, "{id:?}");
    }
    assert_eq!(kws(CardId::Entropy, 1), Keywords::INNATE);
    assert_eq!(kws(CardId::HelloWorld, 1), Keywords::INNATE);
    assert_eq!(kws(CardId::Entropy, 0), Keywords::empty());
}

#[test]
fn catastrophe_plays_random_cards_from_the_draw_pile() {
    for (up, n) in [(0u8, 2i32), (1, 3)] {
        let mut s = solo(CardId::Catastrophe, up);
        for _ in 0..4 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        put(&mut s, CardId::Wound, PileType::Draw);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::Catastrophe);
        assert_eq!(h - hp(&s, e), 6 * n, "unplayable cards are never picked while playable ones exist");
        assert_eq!(count_in(&s, PileType::Draw, STRIKE) as i32, 4 - n);
        assert_eq!(count_in(&s, PileType::Draw, CardId::Wound), 1);
    }
}

#[test]
fn catastrophe_falls_back_to_unplayable_cards() {
    let mut s = solo(CardId::Catastrophe, 0);
    put(&mut s, CardId::Wound, PileType::Draw);
    go(&mut s, CardId::Catastrophe);
    // The Wound is "auto-played": it just moves to its result pile.
    assert_eq!(count_in(&s, PileType::Draw, CardId::Wound), 0);
    assert_eq!(count_in(&s, PileType::Discard, CardId::Wound), 1);
}

#[test]
fn clash_needs_an_all_attack_hand() {
    let s = mixed(CardId::Clash, 0);
    assert!(!playable(&s, CardId::Clash));
    let s = start("CS", &[(CardId::Clash, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0), (STRIKE, 0)], &[DUMMY]);
    assert!(playable(&s, CardId::Clash));
    let s = start("CS", &[(CardId::Clash, 0)], &[DUMMY]);
    assert!(playable(&s, CardId::Clash));
}

#[test]
fn dark_shackles_removes_strength_this_turn() {
    for (up, n) in [(0u8, 9i32), (1, 15)] {
        let mut s = solo(CardId::DarkShackles, up);
        let e = e0(&s);
        play(&mut s, CardId::DarkShackles, Some(e));
        assert_eq!(power(&s, e, PowerId::StrengthPower), -n);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::DarkShackles]);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, e, PowerId::StrengthPower), 0);
    }
}

#[test]
fn debt_loses_up_to_ten_gold() {
    let mut s = solo(CardId::Debt, 0);
    s.g.player.gold = 25;
    end_turns(&mut s, 1);
    assert_eq!(s.g.player.gold, 15);
    let mut s = solo(CardId::Debt, 0);
    s.g.player.gold = 4;
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!((s.g.player.gold, player_hp(&s)), (0, h));
    assert_eq!(kws(CardId::Debt, 0), Keywords::UNPLAYABLE);
}

#[test]
fn discovery_offers_three_distinct_character_cards() {
    let mut s = solo(CardId::Discovery, 0);
    go(&mut s, CardId::Discovery);
    assert_eq!(s.context(), Context::Choice(SelectKind::ChooseACard));
    let (req, _) = s.pending_choice().unwrap();
    let opts = req.cards.clone();
    assert_eq!(opts.len(), 3);
    assert!(req.can_skip);
    let ids: Vec<CardId> = opts.iter().map(|c| s.g.card(*c).id).collect();
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2]);
    for id in &ids {
        assert_eq!(id.def().pool, Some(CardPoolId::IroncladCardPool));
        assert!(!matches!(id.def().rarity, CardRarity::Basic | CardRarity::Ancient | CardRarity::Event));
    }
    s.step(Action::Select { idx: 1 });
    assert_eq!(s.context(), Context::CombatPlay);
    let got = *s.g.combat().hand.last().unwrap();
    assert_eq!(s.g.card(got).id, ids[1]);
    assert_eq!(cost(&s, got).max(0), 0, "free this turn");
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Discovery]);
    // Next turn the cost is back.
    if !has_kw(&s, got, Keywords::ETHEREAL) && ids[1].def().cost > 0 {
        end_turns(&mut s, 1);
        if s.g.card(got).pile.is_combat_pile() {
            assert_eq!(cost(&s, got), ids[1].def().cost as i32);
        }
    }
}

#[test]
fn discovery_can_be_skipped_and_upgrade_keeps_it() {
    let mut s = solo(CardId::Discovery, 1);
    go(&mut s, CardId::Discovery);
    s.step(Action::Skip);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(s.g.combat().hand.len(), 4);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Discovery], "upgraded: no Exhaust");
    assert_eq!(kws(CardId::Discovery, 0), Keywords::EXHAUST);
}

#[test]
fn knowledge_demon_curses_apply_their_power_when_chosen() {
    use sts2_content_cards_shared as cs;
    type F = fn(&mut sts2::core::exec::Cx, CardUid) -> sts2::core::exec::R;
    let table: [(CardId, PowerId, i32, F); 4] = [
        (CardId::Disintegration, PowerId::DisintegrationPower, 6, cs::disintegration::on_chosen),
        (CardId::MindRot, PowerId::MindRotPower, 1, cs::mind_rot::on_chosen),
        (CardId::Sloth, PowerId::SlothPower, 3, cs::sloth::on_chosen),
        (CardId::WasteAway, PowerId::WasteAwayPower, 1, cs::waste_away::on_chosen),
    ];
    for (id, pw, n, f) in table {
        let mut s = solo(STRIKE, 0);
        let c = s.with_cx(|cx| Ok(combat::create_card(cx.g, id)));
        s.with_cx(|cx| f(cx, c));
        assert_eq!(power(&s, P, pw), n, "{id:?}");
        assert_eq!(id.def().max_upgrade, 0);
        assert!(!id.def().gen_in_combat);
    }
}

#[test]
fn distraction_adds_a_free_random_skill() {
    let mut s = solo(CardId::Distraction, 0);
    go(&mut s, CardId::Distraction);
    let got = *s.g.combat().hand.last().unwrap();
    assert_eq!(s.g.card(got).ty(), CardType::Skill);
    assert_eq!(s.g.card(got).def().pool, Some(CardPoolId::IroncladCardPool));
    assert!(cost(&s, got) <= 0);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Distraction]);
    assert_eq!(upgrade_cost_delta(CardId::Distraction), -1);
}

#[test]
fn doubt_and_shame_apply_a_debuff_that_survives_the_enemy_turn() {
    for (id, pw) in [(CardId::Doubt, PowerId::WeakPower), (CardId::Shame, PowerId::FrailPower)] {
        let mut s = solo(id, 0);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, pw), 1, "{id:?}: the first tick is skipped");
        assert_eq!(kws(id, 0), Keywords::UNPLAYABLE);
        // Already debuffed (by an older application whose skip is used up): it just stacks and
        // ticks normally; the card does not re-arm the skip.
        let mut s = solo(id, 0);
        apply_power(&mut s, P, pw, 1);
        let p = s.g.get_power(P, pw).unwrap();
        s.g.power_mut(p).skip_next_duration_tick = false;
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, pw), 1, "{id:?}: 1 + 1, then one tick");
    }
}

#[test]
fn dramatic_entrance_hits_everyone() {
    for (up, dmg) in [(0, 11), (1, 15)] {
        let mut s = duo(CardId::DramaticEntrance, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::DramaticEntrance);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
    assert_eq!(kws(CardId::DramaticEntrance, 0), Keywords::EXHAUST | Keywords::INNATE);
}

#[test]
fn dual_wield_copies_an_attack_or_power() {
    for (up, n) in [(0u8, 1usize), (1, 2)] {
        let mut s = start("CS", &[(CardId::DualWield, up), (CardId::Bash, 1), (CardId::Inflame, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
        go(&mut s, CardId::DualWield);
        assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
        let (req, _) = s.pending_choice().unwrap();
        let ids: Vec<CardId> = req.cards.iter().map(|c| s.g.card(*c).id).collect();
        assert_eq!(ids, vec![CardId::Bash, CardId::Inflame], "skills are filtered out");
        pick_card(&mut s, CardId::Bash);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), 1 + n);
        assert!(s.g.combat().hand.iter().filter(|c| s.g.card(**c).id == CardId::Bash).all(|c| s.g.card(*c).is_upgraded()));
    }
}

#[test]
fn dual_wield_without_candidates_does_nothing() {
    let mut s = solo(CardId::DualWield, 0);
    go(&mut s, CardId::DualWield);
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(s.g.combat().hand.len(), 4);
}

#[test]
fn enlightenment_reduces_costs_to_one() {
    let mut s = start("CS", &[(CardId::Enlightenment, 0), (CardId::Bludgeon, 0), (CardId::Bash, 0), (DEF, 0), (CardId::Anger, 0)], &[DUMMY]);
    let (bl, ba, d, a) =
        (find(&s, PileType::Hand, CardId::Bludgeon), find(&s, PileType::Hand, CardId::Bash), find(&s, PileType::Hand, DEF), find(&s, PileType::Hand, CardId::Anger));
    assert_eq!((cost(&s, bl), cost(&s, ba), cost(&s, d), cost(&s, a)), (3, 2, 1, 0));
    go(&mut s, CardId::Enlightenment);
    assert_eq!((cost(&s, bl), cost(&s, ba), cost(&s, d), cost(&s, a)), (1, 1, 1, 0), "reduce only");
    end_turns(&mut s, 1);
    assert_eq!((cost(&s, bl), cost(&s, ba)), (3, 2), "this turn only");
    // Upgraded: for the whole combat.
    let mut s = start("CS", &[(CardId::Enlightenment, 1), (CardId::Bludgeon, 0), (CardId::Bash, 0), (DEF, 0), (CardId::Anger, 0)], &[DUMMY]);
    let (bl, ba) = (find(&s, PileType::Hand, CardId::Bludgeon), find(&s, PileType::Hand, CardId::Bash));
    go(&mut s, CardId::Enlightenment);
    end_turns(&mut s, 1);
    assert_eq!((cost(&s, bl), cost(&s, ba)), (1, 1));
    assert_eq!(kws(CardId::Enlightenment, 0), Keywords::EXHAUST);
}

#[test]
fn enthralled_must_be_played_first() {
    let mut s = mixed(CardId::Enthralled, 0);
    assert!(!playable(&s, STRIKE));
    assert!(!playable(&s, DEF));
    assert!(playable(&s, CardId::Enthralled));
    // Auto-plays are not stopped.
    let c = put(&mut s, STRIKE, PileType::Draw);
    let e = e0(&s);
    let h = hp(&s, e);
    s.with_cx(|cx| CardCmd::auto_play(cx, c, Some(e), sts2::core::hooks::AutoPlayType::Default, false));
    assert_eq!(h - hp(&s, e), 6);
    go(&mut s, CardId::Enthralled);
    assert_eq!(en(&s), 20 - CardId::Enthralled.def().cost as i32);
    assert!(playable(&s, STRIKE));
    assert_eq!(kws(CardId::Enthralled, 0), Keywords::ETERNAL);
    // Only while it is in the hand.
    let mut s = mixed(STRIKE, 0);
    put(&mut s, CardId::Enthralled, PileType::Draw);
    assert!(playable(&s, STRIKE));
}

#[test]
fn entrench_doubles_block() {
    let mut s = solo(CardId::Entrench, 0);
    go(&mut s, DEF);
    go(&mut s, CardId::Entrench);
    assert_eq!(block(&s, P), 10);
    // Unpowered: Frail does not reduce the doubling (5 * 0.75 = 3 from the Defend, then +3).
    let mut s = solo(CardId::Entrench, 0);
    apply_power(&mut s, P, PowerId::FrailPower, 2);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 3);
    go(&mut s, CardId::Entrench);
    assert_eq!(block(&s, P), 6);
    assert_eq!(upgrade_cost_delta(CardId::Entrench), -1);
    // With no block nothing happens.
    assert_eq!(block(&played(CardId::Entrench, 0), P), 0);
}

#[test]
fn entropy_power_transforms_a_chosen_card_each_turn() {
    let mut s = solo(CardId::Entropy, 0);
    go(&mut s, CardId::Entropy);
    end_turns(&mut s, 1);
    assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (1, 1));
    assert_eq!(req.prompt, sts2::core::exec::Prompt::Transform);
    let chosen = req.cards[0];
    let n = req.cards.len();
    let before = rng_counter(&s, Stream::CombatCardSelection);
    s.step(Action::Select { idx: 0 });
    assert_eq!(s.context(), Context::CombatPlay);
    assert_eq!(rng_counter(&s, Stream::CombatCardSelection) - before, 1);
    assert_eq!(s.g.combat().hand.len(), n);
    assert!(!s.g.combat().hand.contains(&chosen));
    // The replacement sits where the original was and is a different Ironclad card.
    let new = s.g.combat().hand[0];
    assert_ne!(s.g.card(new).id, DEF);
    assert_eq!(s.g.card(new).def().pool, Some(CardPoolId::IroncladCardPool));
}

#[test]
fn equilibrium_blocks_and_retains_the_hand() {
    let s = played(CardId::Equilibrium, 0);
    assert_eq!((block(&s, P), power(&s, P, PowerId::RetainHandPower)), (13, 1));
    let s = played(CardId::Equilibrium, 1);
    assert_eq!((block(&s, P), power(&s, P, PowerId::RetainHandPower)), (16, 1));
}

#[test]
fn exterminate_hits_all_enemies_four_times() {
    for (up, dmg) in [(0, 12), (1, 16)] {
        let mut s = duo(CardId::Exterminate, up);
        let (a, b) = (enemy(&s, 0), enemy(&s, 1));
        let (ha, hb) = (hp(&s, a), hp(&s, b));
        go(&mut s, CardId::Exterminate);
        assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (dmg, dmg));
    }
    // Strength applies per hit: (3 + 2) * 4.
    let mut s = solo(CardId::Exterminate, 0);
    apply_power(&mut s, P, PowerId::StrengthPower, 2);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::Exterminate);
    assert_eq!(h - hp(&s, e), 20);
}

#[test]
fn fasten_power_adds_block_to_defends_only() {
    let mut s = start("CS", &[(CardId::Fasten, 0), (DEF, 0), (CardId::ShrugItOff, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
    go(&mut s, CardId::Fasten);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 9);
    go(&mut s, CardId::ShrugItOff);
    assert_eq!(block(&s, P), 9 + 8, "not a Defend");
    // Unpowered block is untouched; powered block without a card source gets the bonus (as in C#).
    gain_block(&mut s, 5);
    assert_eq!(block(&s, P), 22);
    s.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(1), ValueProp::MOVE, None).map(|_| ()));
    assert_eq!(block(&s, P), 22 + 1 + 4);
    // Frail applies after the bonus: (5 + 6) * 0.75 = 8.25 -> 8.
    let mut s = solo(CardId::Fasten, 1);
    go(&mut s, CardId::Fasten);
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, DEF);
    assert_eq!(block(&s, P), 8);
}

#[test]
fn finesse_and_flash_of_steel_draw_a_card() {
    for (up, b) in [(0u8, 4), (1, 7)] {
        let mut s = solo(CardId::Finesse, up);
        put(&mut s, STRIKE, PileType::Draw);
        put(&mut s, STRIKE, PileType::Draw);
        go(&mut s, CardId::Finesse);
        assert_eq!((block(&s, P), count_in(&s, PileType::Hand, STRIKE)), (b, 1));
        assert_eq!(en(&s), 20, "costs 0");
    }
    for (up, d) in [(0u8, 5), (1, 8)] {
        let mut s = solo(CardId::FlashOfSteel, up);
        put(&mut s, STRIKE, PileType::Draw);
        put(&mut s, STRIKE, PileType::Draw);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::FlashOfSteel);
        assert_eq!((h - hp(&s, e), count_in(&s, PileType::Hand, STRIKE)), (d, 1));
        assert_eq!(en(&s), 20, "costs 0");
    }
}

#[test]
fn fisticuffs_blocks_for_the_damage_dealt() {
    let s = played(CardId::Fisticuffs, 0);
    assert_eq!(block(&s, P), 7);
    assert_eq!(dealt(CardId::Fisticuffs, 0), 7);
    let s = played(CardId::Fisticuffs, 1);
    assert_eq!(block(&s, P), 9);
    // Vulnerable target: 7 * 1.5 = 10.5 -> 10 damage, 10 block.
    let mut s = solo(CardId::Fisticuffs, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    go(&mut s, CardId::Fisticuffs);
    assert_eq!(block(&s, P), 10);
    // Blocked damage counts (TotalDamage), and the block gained is powered: Frail reduces it (7 * 0.75 = 5.25 -> 5).
    let mut s = solo(CardId::Fisticuffs, 0);
    let e = e0(&s);
    s.with_cx(|cx| CreatureCmd::gain_block(cx, e, Dec::from_i32(4), ValueProp::UNPOWERED, None).map(|_| ()));
    apply_power(&mut s, P, PowerId::FrailPower, 1);
    go(&mut s, CardId::Fisticuffs);
    assert_eq!(block(&s, P), 5);
    // Overkill counts too.
    let mut s = start("CS", &[(CardId::Fisticuffs, 0), (DEF, 0)], &[MonsterId::OneHpMonster, DUMMY]);
    let e = e0(&s);
    play(&mut s, CardId::Fisticuffs, Some(e));
    assert_eq!(block(&s, P), 7);
}

#[test]
fn frantic_escape_costs_more_each_play_and_pushes_the_sandpit_back() {
    let mut s = solo(CardId::FranticEscape, 0);
    let u = find(&s, PileType::Hand, CardId::FranticEscape);
    assert_eq!(cost(&s, u), 1);
    go(&mut s, CardId::FranticEscape);
    assert_eq!(cost(&s, u), 2);
    assert_eq!(en(&s), 19);
    assert_eq!(s.g.card(u).pile, PileType::Discard);
    // With a Sandpit aimed at the player its counter goes up by 1.
    let mut s = solo(CardId::FranticEscape, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::SandpitPower, 4);
    let p = s.g.get_power(e, PowerId::SandpitPower).unwrap();
    s.g.power_mut(p).target = Some(P);
    go(&mut s, CardId::FranticEscape);
    assert_eq!(power(&s, e, PowerId::SandpitPower), 5);
    assert!(!CardId::FranticEscape.def().gen_in_combat);
}

#[test]
fn fuel_production_luminesce_give_energy() {
    for (id, up, gain, drawn) in [
        (CardId::Fuel, 0u8, 1, 1usize),
        (CardId::Fuel, 1, 1, 2),
        (CardId::Production, 0, 2, 0),
        (CardId::Production, 1, 3, 0),
        (CardId::Luminesce, 0, 2, 0),
        (CardId::Luminesce, 1, 3, 0),
    ] {
        let mut s = solo(id, up);
        for _ in 0..3 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        let u = find(&s, PileType::Hand, id);
        let c = cost(&s, u);
        go(&mut s, id);
        assert_eq!(en(&s), 20 - c + gain, "{id:?}+{up}");
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), drawn, "{id:?}+{up}");
        assert_eq!(s.g.card(u).pile, PileType::Exhaust);
    }
    assert_eq!(kws(CardId::Luminesce, 0), Keywords::EXHAUST | Keywords::RETAIN);
}

// ------------------------------------------------------------------ cards: G..R

#[test]
fn gold_axe_counts_cards_played_this_combat() {
    let mut s = solo(CardId::GoldAxe, 0);
    let e = e0(&s);
    let u = find(&s, PileType::Hand, CardId::GoldAxe);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(0));
    go(&mut s, DEF);
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(3));
    let h = hp(&s, e);
    go(&mut s, CardId::GoldAxe);
    assert_eq!(h - hp(&s, e), 3, "its own play is not finished yet");
    assert_eq!(kws(CardId::GoldAxe, 0), Keywords::empty());
    assert_eq!(kws(CardId::GoldAxe, 1), Keywords::RETAIN);
    // Plays from earlier turns count: 4 so far (three Defends and the axe), plus one more Defend.
    end_turns(&mut s, 1);
    go(&mut s, DEF);
    let h = hp(&s, e);
    if hand_ids(&s).contains(&CardId::GoldAxe) {
        go(&mut s, CardId::GoldAxe);
        assert_eq!(h - hp(&s, e), 5);
    }
}

#[test]
fn guilty_leaves_the_deck_after_five_combats() {
    use sts2_content_cards_shared::guilty::COMBATS_SEEN;
    let mut s = game("CS", CharacterId::Ironclad, &[(CardId::Guilty, 0), (STRIKE, 0)], &[]);
    let g = s.g.player.deck[0];
    assert_eq!(s.g.card(g).id, CardId::Guilty);
    assert_eq!(s.g.card(g).var_int(Var::Combats), 5);
    let room = sts2::core::hooks::RoomInfo { room_type: RoomType::Monster, encounter: None, is_combat: true };
    for i in 1..=4 {
        s.with_cx(|cx| hook::after_combat_end(cx, &room));
        assert_eq!(s.g.card(g).state[COMBATS_SEEN], i);
        assert_eq!(s.g.card(g).var_int(Var::Combats), 5 - i);
        assert_eq!(s.g.player.deck.len(), 2);
    }
    s.with_cx(|cx| hook::after_combat_end(cx, &room));
    assert_eq!(s.g.player.deck.len(), 1);
    assert_eq!(s.g.card(s.g.player.deck[0]).id, STRIKE);
    assert_eq!(CardId::Guilty.def().keywords, Keywords::UNPLAYABLE);
}

#[test]
fn guilty_counts_a_real_combat_once() {
    use sts2_content_cards_shared::guilty::COMBATS_SEEN;
    let mut s = start("CS", &[(CardId::Guilty, 0), (STRIKE, 0)], &[MonsterId::OneHpMonster]);
    let e = e0(&s);
    play(&mut s, STRIKE, Some(e));
    assert!(!s.in_combat());
    let g = s.g.player.deck.iter().copied().find(|c| s.g.card(*c).id == CardId::Guilty).unwrap();
    assert_eq!(s.g.card(g).state[COMBATS_SEEN], 1, "only the deck copy counts");
}

#[test]
fn hand_of_greed_pays_out_on_a_kill() {
    assert_eq!(dealt(CardId::HandOfGreed, 0), 20);
    assert_eq!(dealt(CardId::HandOfGreed, 1), 25);
    for (up, gold) in [(0u8, 20), (1, 25)] {
        let mut s = start("CS", &[(CardId::HandOfGreed, up), (DEF, 0)], &[MonsterId::TenHpMonster, DUMMY]);
        let g0 = s.g.player.gold;
        let e = e0(&s);
        play(&mut s, CardId::HandOfGreed, Some(e));
        assert_eq!(s.g.player.gold - g0, gold);
    }
    // No kill, no gold.
    let mut s = solo(CardId::HandOfGreed, 0);
    let g0 = s.g.player.gold;
    go(&mut s, CardId::HandOfGreed);
    assert_eq!(s.g.player.gold, g0);
    assert!(!CardId::HandOfGreed.def().gen_in_combat);
}

#[test]
fn hidden_gem_adds_replays_to_a_card_in_the_draw_pile() {
    for (up, n) in [(0u8, 2), (1, 3)] {
        let mut s = solo(CardId::HiddenGem, up);
        let strike = put(&mut s, STRIKE, PileType::Draw);
        put(&mut s, CardId::Wound, PileType::Draw);
        put(&mut s, CardId::Slimed, PileType::Draw);
        put(&mut s, CardId::Injury, PileType::Draw);
        let before = rng_counter(&s, Stream::CombatCardSelection);
        go(&mut s, CardId::HiddenGem);
        assert_eq!(s.g.card(strike).base_replay_count, n, "the only Attack/Skill/Power");
        assert_eq!(rng_counter(&s, Stream::CombatCardSelection) - before, 1);
    }
    // No Attack/Skill/Power: any playable non-curse card (a Slimed here).
    let mut s = solo(CardId::HiddenGem, 0);
    let slimed = put(&mut s, CardId::Slimed, PileType::Draw);
    let wound = put(&mut s, CardId::Wound, PileType::Draw);
    let curse = put(&mut s, CardId::SporeMind, PileType::Draw);
    go(&mut s, CardId::HiddenGem);
    assert_eq!((s.g.card(slimed).base_replay_count, s.g.card(wound).base_replay_count, s.g.card(curse).base_replay_count), (2, 0, 0));
    // A card that already replays is skipped; an empty draw pile draws no random number.
    let mut s = solo(CardId::HiddenGem, 0);
    let a = put(&mut s, STRIKE, PileType::Draw);
    s.g.card_mut(a).base_replay_count = 1;
    go(&mut s, CardId::HiddenGem);
    assert_eq!(s.g.card(a).base_replay_count, 1);
    let mut s = solo(CardId::HiddenGem, 0);
    let before = rng_counter(&s, Stream::CombatCardSelection);
    go(&mut s, CardId::HiddenGem);
    assert_eq!(rng_counter(&s, Stream::CombatCardSelection), before);
}

#[test]
fn hidden_gem_replay_actually_replays() {
    let mut s = solo(CardId::HiddenGem, 0);
    let strike = put(&mut s, STRIKE, PileType::Draw);
    go(&mut s, CardId::HiddenGem);
    draw(&mut s, 1);
    assert_eq!(s.g.card(strike).pile, PileType::Hand);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, STRIKE);
    assert_eq!(h - hp(&s, e), 18, "played three times");
}

#[test]
fn impatience_draws_without_attacks_in_hand() {
    for (up, n) in [(0u8, 2usize), (1, 3)] {
        let mut s = solo(CardId::Impatience, up);
        for _ in 0..4 {
            put(&mut s, CardId::Bash, PileType::Draw);
        }
        go(&mut s, CardId::Impatience);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), n);
    }
    let mut s = mixed(CardId::Impatience, 0);
    for _ in 0..4 {
        put(&mut s, CardId::Bash, PileType::Draw);
    }
    go(&mut s, CardId::Impatience);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), 0);
}

#[test]
fn jack_of_all_trades_adds_colorless_cards() {
    for (up, n) in [(0u8, 1usize), (1, 2)] {
        let mut s = solo(CardId::JackOfAllTrades, up);
        go(&mut s, CardId::JackOfAllTrades);
        let hand = hand_ids(&s);
        assert_eq!(hand.len(), 4 + n);
        let new: Vec<CardId> = hand[4..].to_vec();
        for id in &new {
            assert_eq!(id.def().pool, Some(CardPoolId::ColorlessCardPool));
            assert_ne!(*id, CardId::JackOfAllTrades);
            assert!(id.def().gen_in_combat && id.def().mp != MpConstraint::MultiplayerOnly);
        }
        if n == 2 {
            assert_ne!(new[0], new[1], "distinct");
        }
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::JackOfAllTrades]);
    }
}

#[test]
fn jackpot_adds_zero_cost_cards() {
    for (up, dmg) in [(0u8, 25), (1, 30)] {
        let mut s = solo(CardId::Jackpot, up);
        let e = e0(&s);
        let h = hp(&s, e);
        let c0 = rng_counter(&s, Stream::CombatCardGeneration);
        go(&mut s, CardId::Jackpot);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(rng_counter(&s, Stream::CombatCardGeneration) - c0, 3, "three independent picks");
        let hand = s.g.combat().hand.clone();
        assert_eq!(hand.len(), 7);
        for c in &hand[4..] {
            let ci = s.g.card(*c);
            assert_eq!((ci.def().cost, ci.def().cost_x), (0, false));
            assert_eq!(ci.def().pool, Some(CardPoolId::IroncladCardPool));
            if up == 1 {
                assert!(ci.is_upgraded() || ci.def().max_upgrade == 0);
            } else {
                assert!(!ci.is_upgraded());
            }
        }
    }
}

#[test]
fn lantern_key_forces_the_war_historian_in_act_three() {
    let mut s = game("CS", CharacterId::Ironclad, &[(CardId::LanternKey, 0), (STRIKE, 0)], &[]);
    let all = vec![RoomType::Monster, RoomType::Shop, RoomType::Event];
    s.g.act_index = 1;
    assert_eq!(hook::modify_unknown_map_point_room_types(&s.g, all.clone()), all);
    assert_eq!(hook::modify_next_event(&s.g, EventId::Wellspring), EventId::Wellspring);
    s.g.act_index = 2;
    assert_eq!(hook::modify_unknown_map_point_room_types(&s.g, all.clone()), vec![RoomType::Event]);
    assert_eq!(hook::modify_next_event(&s.g, EventId::Wellspring), EventId::WarHistorianRepy);
    // Without the key nothing changes.
    let mut s = game("CS", CharacterId::Ironclad, &[(STRIKE, 0)], &[]);
    s.g.act_index = 2;
    assert_eq!(hook::modify_next_event(&s.g, EventId::Wellspring), EventId::Wellspring);
    assert_eq!(CardId::LanternKey.def().keywords, Keywords::UNPLAYABLE);
}

/// A Mad Science configured as the `TinkerTime` event would.
fn mad(ty: i32, rider: i32, up: u8) -> (Sim, CardUid) {
    use sts2_content_cards_shared::mad_science as ms;
    let mut s = solo(STRIKE, 0);
    for _ in 0..4 {
        put(&mut s, CardId::Bash, PileType::Draw);
    }
    let c = s.with_cx(|cx| {
        let c = combat::create_card(cx.g, CardId::MadScience);
        for _ in 0..up {
            card::upgrade_internal(cx.g, c);
        }
        cx.card_mut(c).state[ms::TINKER_TIME_TYPE] = ty;
        cx.card_mut(c).state[ms::TINKER_TIME_RIDER] = rider;
        CardPileCmd::add(cx, c, PileType::Hand, CardPilePosition::Bottom, None)?;
        Ok(c)
    });
    (s, c)
}

#[test]
fn mad_science_base_effects() {
    use sts2_content_cards_shared::mad_science as ms;
    // Attack: 12 damage, targets an enemy.
    let (mut s, c) = mad(ms::TYPE_ATTACK, ms::RIDER_NONE, 0);
    assert_eq!(card::target_type(&s.g, c), TargetType::AnyEnemy);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::MadScience);
    assert_eq!(h - hp(&s, e), 12);
    // Violence: three hits.
    let (mut s, _) = mad(ms::TYPE_ATTACK, ms::RIDER_VIOLENCE, 0);
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::MadScience);
    assert_eq!(h - hp(&s, e), 36);
    // Skill: 8 block, targets self.
    let (mut s, c) = mad(ms::TYPE_SKILL, ms::RIDER_NONE, 0);
    assert_eq!(card::target_type(&s.g, c), TargetType::Self_);
    assert!(sts2::core::registry::card_b(CardId::MadScience).gains_block(&s.g, c));
    go(&mut s, CardId::MadScience);
    assert_eq!(block(&s, P), 8);
    // Upgrade only adds Innate.
    let (s, c) = mad(ms::TYPE_SKILL, ms::RIDER_NONE, 1);
    assert!(has_kw(&s, c, Keywords::INNATE));
}

#[test]
fn mad_science_riders() {
    use sts2_content_cards_shared::mad_science as ms;
    let (mut s, _) = mad(ms::TYPE_ATTACK, ms::RIDER_SAPPING, 0);
    let e = e0(&s);
    go(&mut s, CardId::MadScience);
    assert_eq!((power(&s, e, PowerId::WeakPower), power(&s, e, PowerId::VulnerablePower)), (2, 2));
    let (mut s, _) = mad(ms::TYPE_ATTACK, ms::RIDER_CHOKING, 0);
    let e = e0(&s);
    go(&mut s, CardId::MadScience);
    assert_eq!(power(&s, e, PowerId::StranglePower), 6);
    let (mut s, _) = mad(ms::TYPE_SKILL, ms::RIDER_ENERGIZED, 0);
    go(&mut s, CardId::MadScience);
    assert_eq!((en(&s), block(&s, P)), (20 - 1 + 2, 8));
    let (mut s, _) = mad(ms::TYPE_SKILL, ms::RIDER_WISDOM, 0);
    go(&mut s, CardId::MadScience);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), 3);
    let (mut s, _) = mad(ms::TYPE_SKILL, ms::RIDER_CHAOS, 0);
    let n = s.g.combat().hand.len();
    go(&mut s, CardId::MadScience);
    assert_eq!(s.g.combat().hand.len(), n);
    let new = *s.g.combat().hand.last().unwrap();
    assert!(cost(&s, new) <= 0);
    assert_eq!(s.g.card(new).def().pool, Some(CardPoolId::IroncladCardPool));
    // Power riders.
    let (mut s, _) = mad(ms::TYPE_POWER, ms::RIDER_EXPERTISE, 0);
    go(&mut s, CardId::MadScience);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (2, 2));
    let (mut s, _) = mad(ms::TYPE_POWER, ms::RIDER_CURIOUS, 0);
    go(&mut s, CardId::MadScience);
    assert_eq!(power(&s, P, PowerId::CuriousPower), 1);
    let (mut s, _) = mad(ms::TYPE_POWER, ms::RIDER_IMPROVEMENT, 0);
    go(&mut s, CardId::MadScience);
    assert_eq!(power(&s, P, PowerId::ImprovementPower), 1);
}

#[test]
fn master_of_strategy_draws() {
    for (up, n) in [(0u8, 3usize), (1, 4)] {
        let mut s = solo(CardId::MasterOfStrategy, up);
        for _ in 0..5 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        go(&mut s, CardId::MasterOfStrategy);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE), n);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::MasterOfStrategy]);
        assert_eq!(en(&s), 20, "costs 0");
    }
}

#[test]
fn maul_buffs_every_maul() {
    let mut s = start("CS", &[(CardId::Maul, 0), (CardId::Maul, 0), (CardId::Maul, 1), (DEF, 0), (DEF, 0)], &[DUMMY]);
    let e = e0(&s);
    let mut mauls: Vec<CardUid> = s.g.combat().hand.iter().copied().filter(|c| s.g.card(*c).id == CardId::Maul).collect();
    mauls.sort_by_key(|c| s.g.card(*c).upgrade);
    let dmg = |s: &Sim, c: CardUid| s.g.card(c).var_int(Var::Damage);
    assert_eq!((dmg(&s, mauls[0]), dmg(&s, mauls[1]), dmg(&s, mauls[2])), (5, 5, 6));
    let h = hp(&s, e);
    play_uid(&mut s, mauls[0], Some(e));
    assert_eq!(h - hp(&s, e), 10, "two hits of 5");
    assert_eq!((dmg(&s, mauls[0]), dmg(&s, mauls[1]), dmg(&s, mauls[2])), (6, 6, 7), "every Maul, the played one included");
    let h = hp(&s, e);
    play_uid(&mut s, mauls[1], Some(e));
    assert_eq!(h - hp(&s, e), 12);
    // The upgraded one increases by 2.
    let h = hp(&s, e);
    play_uid(&mut s, mauls[2], Some(e));
    assert_eq!(h - hp(&s, e), 16, "two hits of 6 + 1 + 1");
    assert_eq!((dmg(&s, mauls[0]), dmg(&s, mauls[1]), dmg(&s, mauls[2])), (9, 9, 10));
    // A downgrade keeps the damage gained from plays: 5 + 4.
    CardCmd::downgrade(&mut s.g, mauls[2]);
    assert_eq!(dmg(&s, mauls[2]), 9);
    assert_eq!(s.g.card(mauls[2]).var_int(Var::Increase), 1);
}

#[test]
fn metamorphosis_shuffles_free_attacks_into_the_draw_pile() {
    for (up, n) in [(0u8, 3usize), (1, 5)] {
        let mut s = solo(CardId::Metamorphosis, up);
        go(&mut s, CardId::Metamorphosis);
        let dp = s.g.combat().draw.clone();
        assert_eq!(dp.len(), n);
        for c in dp {
            assert_eq!(s.g.card(c).ty(), CardType::Attack);
            assert!(cost(&s, c) <= 0, "free this combat");
        }
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Metamorphosis]);
    }
}

#[test]
fn mind_blast_hits_for_the_draw_pile_size() {
    let mut s = solo(CardId::MindBlast, 0);
    for _ in 0..7 {
        put(&mut s, STRIKE, PileType::Draw);
    }
    let e = e0(&s);
    let h = hp(&s, e);
    go(&mut s, CardId::MindBlast);
    assert_eq!(h - hp(&s, e), 7);
    assert_eq!(dealt(CardId::MindBlast, 0), 0);
    assert_eq!(kws(CardId::MindBlast, 0), Keywords::INNATE);
    assert_eq!(upgrade_cost_delta(CardId::MindBlast), -1);
}

#[test]
fn minion_cards() {
    assert_eq!(block(&played(CardId::MinionSacrifice, 0), P), 8);
    assert_eq!(block(&played(CardId::MinionSacrifice, 1), P), 11);
    for (up, d) in [(0u8, 6), (1, 9)] {
        let mut s = solo(CardId::MinionStrike, up);
        put(&mut s, CardId::Bash, PileType::Draw);
        put(&mut s, CardId::Bash, PileType::Draw);
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::MinionStrike);
        assert_eq!((h - hp(&s, e), count_in(&s, PileType::Hand, CardId::Bash)), (d, 1));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::MinionStrike]);
    }
    for id in [CardId::MinionSacrifice, CardId::MinionStrike, CardId::MinionDiveBomb] {
        assert!(id.def().tags.contains(Tags::MINION));
        assert_eq!(id.def().keywords, Keywords::EXHAUST);
    }
    assert!(CardId::MinionStrike.def().tags.contains(Tags::STRIKE));
}

#[test]
fn neows_fury_returns_cards_from_the_discard_pile() {
    for (up, dmg, n) in [(0u8, 10, 2u16), (1, 14, 3)] {
        let mut s = solo(CardId::NeowsFury, up);
        for _ in 0..4 {
            put(&mut s, CardId::Bash, PileType::Discard);
        }
        let e = e0(&s);
        let h = hp(&s, e);
        go(&mut s, CardId::NeowsFury);
        assert_eq!(h - hp(&s, e), dmg);
        assert_eq!(s.context(), Context::Choice(SelectKind::CombatPile));
        let (req, _) = s.pending_choice().unwrap();
        assert_eq!((req.min, req.max, req.cards.len()), (0, n, 4));
        s.step(Action::Select { idx: 0 });
        s.step(Action::Select { idx: 1 });
        s.step(Action::Confirm);
        assert_eq!(s.context(), Context::CombatPlay);
        assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), 2);
        assert_eq!(count_in(&s, PileType::Discard, CardId::Bash), 2);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::NeowsFury]);
    }
}

#[test]
fn neows_fury_is_limited_by_hand_space() {
    let mut s = solo(CardId::NeowsFury, 0);
    for _ in 0..5 {
        give(&mut s, STRIKE, 0);
    }
    for _ in 0..3 {
        put(&mut s, CardId::Bash, PileType::Discard);
    }
    assert_eq!(s.g.combat().hand.len(), 10);
    go(&mut s, CardId::NeowsFury);
    // Nine cards left in hand: room for one.
    let (req, _) = s.pending_choice().unwrap();
    assert_eq!((req.min, req.max), (0, 1));
    s.step(Action::Confirm);
    assert_eq!(count_in(&s, PileType::Hand, CardId::Bash), 0);
}

#[test]
fn normality_stops_the_fourth_card() {
    let mut s = start("CS", &[(CardId::Normality, 0), (DEF, 0), (DEF, 0), (DEF, 0), (DEF, 0)], &[DUMMY]);
    let u = find(&s, PileType::Hand, CardId::Normality);
    let calc = |s: &Sim| vars::calculate(&s.g, u, Var::CalculatedCards, None);
    assert_eq!(calc(&s), Dec::from_i32(3));
    go(&mut s, DEF);
    go(&mut s, DEF);
    assert_eq!(calc(&s), Dec::from_i32(1));
    assert!(playable(&s, DEF));
    go(&mut s, DEF);
    assert_eq!(calc(&s), Dec::from_i32(0));
    assert!(!playable(&s, DEF), "three cards played this turn");
    // A new turn resets the count.
    end_turns(&mut s, 1);
    if s.g.card(u).pile == PileType::Hand {
        assert!(playable(&s, DEF));
    }
    // Not in hand: no limit.
    let mut s = solo(DEF, 0);
    put(&mut s, CardId::Normality, PileType::Draw);
    for _ in 0..4 {
        go(&mut s, DEF);
    }
    assert!(playable(&s, DEF));
    assert_eq!(CardId::Normality.def().keywords, Keywords::UNPLAYABLE);
}

#[test]
fn omnislice_spreads_the_damage_dealt() {
    for (up, dmg) in [(0u8, 8), (1, 11)] {
        let mut s = start("CS", &[(CardId::Omnislice, up), (DEF, 0)], &[DUMMY, DUMMY, DUMMY]);
        let es: Vec<CreatureId> = (0..3).map(|i| enemy(&s, i)).collect();
        let hs: Vec<i32> = es.iter().map(|e| hp(&s, *e)).collect();
        play(&mut s, CardId::Omnislice, Some(es[1]));
        for i in 0..3 {
            assert_eq!(hs[i] - hp(&s, es[i]), dmg);
        }
    }
    // The splash is the damage actually dealt (Vulnerable target: 12), unpowered: the other
    // enemy's own Vulnerable does not increase it, and blocked damage on the target still counts.
    let mut s = start("CS", &[(CardId::Omnislice, 0), (DEF, 0)], &[DUMMY, DUMMY]);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    apply_power(&mut s, a, PowerId::VulnerablePower, 1);
    apply_power(&mut s, b, PowerId::VulnerablePower, 1);
    s.with_cx(|cx| CreatureCmd::gain_block(cx, a, Dec::from_i32(5), ValueProp::UNPOWERED, None).map(|_| ()));
    let (ha, hb) = (hp(&s, a), hp(&s, b));
    play(&mut s, CardId::Omnislice, Some(a));
    assert_eq!((ha - hp(&s, a), hb - hp(&s, b)), (7, 12));
    // Alone: just the hit.
    assert_eq!(dealt(CardId::Omnislice, 0), 8);
}

#[test]
fn panic_button_blocks_then_forbids_card_block() {
    for (up, b) in [(0u8, 30), (1, 40)] {
        let mut s = solo(CardId::PanicButton, up);
        go(&mut s, CardId::PanicButton);
        assert_eq!((block(&s, P), power(&s, P, PowerId::NoBlockPower)), (b, 2));
        go(&mut s, DEF);
        assert_eq!(block(&s, P), b, "card block is zeroed");
        // Unpowered block and block without a card source still work.
        gain_block(&mut s, 3);
        s.with_cx(|cx| CreatureCmd::gain_block(cx, P, Dec::from_i32(2), ValueProp::MOVE, None).map(|_| ()));
        assert_eq!(block(&s, P), b + 5);
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::PanicButton]);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, PowerId::NoBlockPower), 1);
        go(&mut s, DEF);
        assert_eq!(block(&s, P), 0);
        end_turns(&mut s, 1);
        assert_eq!(power(&s, P, PowerId::NoBlockPower), 0);
        go(&mut s, DEF);
        assert_eq!(block(&s, P), 5);
    }
}

#[test]
fn prolong_carries_block_to_next_turn() {
    let mut s = solo(CardId::Prolong, 0);
    go(&mut s, DEF);
    go(&mut s, DEF);
    go(&mut s, CardId::Prolong);
    assert_eq!(power(&s, P, PowerId::BlockNextTurnPower), 10);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Prolong]);
    // No block: nothing is applied.
    let s = played(CardId::Prolong, 1);
    assert_eq!(power(&s, P, PowerId::BlockNextTurnPower), 0);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Prolong], "upgraded: no Exhaust");
}

#[test]
fn prowess_gives_strength_and_dexterity() {
    let s = played(CardId::Prowess, 0);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (1, 1));
    let s = played(CardId::Prowess, 1);
    assert_eq!((power(&s, P, PowerId::StrengthPower), power(&s, P, PowerId::DexterityPower)), (2, 2));
}

#[test]
fn purity_exhausts_up_to_n_cards() {
    for (up, n) in [(0u8, 3u16), (1, 5)] {
        let mut s = solo(CardId::Purity, up);
        go(&mut s, CardId::Purity);
        assert_eq!(s.context(), Context::Choice(SelectKind::Hand));
        let (req, _) = s.pending_choice().unwrap();
        assert_eq!((req.min, req.max), (0, n.min(4)));
        s.step(Action::Select { idx: 0 });
        s.step(Action::Select { idx: 1 });
        s.step(Action::Confirm);
        assert_eq!(count_in(&s, PileType::Exhaust, DEF), 2);
        assert_eq!(count_in(&s, PileType::Exhaust, CardId::Purity), 1);
        assert_eq!(s.g.combat().hand.len(), 2);
    }
    assert_eq!(kws(CardId::Purity, 0), Keywords::RETAIN | Keywords::EXHAUST);
    // Choosing nothing is allowed.
    let mut s = solo(CardId::Purity, 0);
    go(&mut s, CardId::Purity);
    s.step(Action::Confirm);
    assert_eq!(s.g.combat().hand.len(), 4);
}

#[test]
fn rebound_puts_the_next_card_on_top_of_the_draw_pile() {
    assert_eq!(dealt(CardId::Rebound, 0), 9);
    assert_eq!(dealt(CardId::Rebound, 1), 12);
    let mut s = solo(CardId::Rebound, 0);
    put(&mut s, STRIKE, PileType::Draw);
    go(&mut s, CardId::Rebound);
    assert_eq!(power(&s, P, PowerId::ReboundPower), 1);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Rebound], "the Rebound itself is discarded");
    go(&mut s, DEF);
    assert_eq!(pile_ids(&s, PileType::Draw), vec![DEF, STRIKE]);
    assert_eq!(power(&s, P, PowerId::ReboundPower), 0);
    go(&mut s, DEF);
    assert_eq!(pile_ids(&s, PileType::Discard), vec![CardId::Rebound, DEF]);
    // Unused, it is gone at the end of the turn.
    let mut s = solo(CardId::Rebound, 0);
    go(&mut s, CardId::Rebound);
    end_turns(&mut s, 1);
    assert_eq!(power(&s, P, PowerId::ReboundPower), 0);
}

#[test]
fn rebound_power_ignores_exhausting_cards() {
    let mut s = start("CS", &[(CardId::Rebound, 0), (CardId::Luminesce, 0), (DEF, 0)], &[DUMMY]);
    go(&mut s, CardId::Rebound);
    go(&mut s, CardId::Luminesce);
    assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Luminesce]);
    assert_eq!(power(&s, P, PowerId::ReboundPower), 1, "not consumed");
}

#[test]
fn regret_costs_hp_per_card_in_hand() {
    let mut s = solo(CardId::Regret, 0);
    gain_block(&mut s, 50);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(h - player_hp(&s), 5, "five cards in hand, unblockable");
    let mut s = solo(CardId::Regret, 0);
    go(&mut s, DEF);
    go(&mut s, DEF);
    let h = player_hp(&s);
    end_turns(&mut s, 1);
    assert_eq!(h - player_hp(&s), 3);
    assert_eq!(kws(CardId::Regret, 0), Keywords::UNPLAYABLE);
}

#[test]
fn relax() {
    for (up, b, n) in [(0u8, 15, 2), (1, 17, 3)] {
        let s = played(CardId::Relax, up);
        assert_eq!(block(&s, P), b);
        assert_eq!((power(&s, P, PowerId::DrawCardsNextTurnPower), power(&s, P, PowerId::EnergyNextTurnPower)), (n, n));
        assert_eq!(pile_ids(&s, PileType::Exhaust), vec![CardId::Relax]);
    }
}

#[test]
fn rend_scales_with_debuffs_on_the_target() {
    assert_eq!(dealt(CardId::Rend, 0), 15);
    assert_eq!(dealt(CardId::Rend, 1), 18);
    for (up, base, extra) in [(0u8, 15, 5), (1, 18, 8)] {
        let mut s = solo(CardId::Rend, up);
        let e = e0(&s);
        let u = find(&s, PileType::Hand, CardId::Rend);
        apply_power(&mut s, e, PowerId::WeakPower, 2);
        apply_power(&mut s, e, PowerId::PoisonPower, 1);
        // Buffs do not count; negative Strength is a debuff.
        apply_power(&mut s, e, PowerId::ArtifactPower, 1);
        assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(base + 2 * extra));
        s.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, e, Dec::from_i32(3), None, None).map(|_| ()));
        assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(base + 2 * extra));
        s.with_cx(|cx| PowerCmd::apply(cx, PowerId::StrengthPower, e, Dec::from_i32(-5), None, None).map(|_| ()));
        assert_eq!(power(&s, e, PowerId::StrengthPower), -2);
        assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(base + 3 * extra));
        assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, None), Dec::from_i32(base));
        let h = hp(&s, e);
        go(&mut s, CardId::Rend);
        assert_eq!(h - hp(&s, e), base + 3 * extra);
    }
}

#[test]
fn rend_ignores_temporary_debuffs_and_rounds_down() {
    // Dark Shackles' temporary Strength loss is an ITemporaryPower; the Strength it removes is a debuff.
    let mut s = start("CS", &[(CardId::Rend, 0), (CardId::DarkShackles, 0), (DEF, 0)], &[DUMMY]);
    let e = e0(&s);
    play(&mut s, CardId::DarkShackles, Some(e));
    assert!(s.g.has_power(e, PowerId::DarkShacklesPower));
    let u = find(&s, PileType::Hand, CardId::Rend);
    assert_eq!(vars::calculate(&s.g, u, Var::CalculatedDamage, Some(e)), Dec::from_i32(20), "only the negative Strength counts");
    // Vulnerable: (15 + 5) * 1.5 = 30; with Weak on the attacker 30 * 0.75 = 22.5 -> 22.
    let mut s = solo(CardId::Rend, 0);
    let e = e0(&s);
    apply_power(&mut s, e, PowerId::VulnerablePower, 1);
    apply_power(&mut s, P, PowerId::WeakPower, 1);
    let h = hp(&s, e);
    go(&mut s, CardId::Rend);
    assert_eq!(h - hp(&s, e), 22);
}

#[test]
fn restlessness_needs_an_otherwise_empty_hand() {
    for (up, n) in [(0u8, 2), (1, 3)] {
        let mut s = start("CS", &[(CardId::Restlessness, up)], &[DUMMY]);
        for _ in 0..4 {
            put(&mut s, STRIKE, PileType::Draw);
        }
        let c = cost(&s, find(&s, PileType::Hand, CardId::Restlessness));
        go(&mut s, CardId::Restlessness);
        assert_eq!(count_in(&s, PileType::Hand, STRIKE) as i32, n);
        assert_eq!(en(&s), 20 - c + n);
    }
    let mut s = solo(CardId::Restlessness, 0);
    put(&mut s, STRIKE, PileType::Draw);
    let c = cost(&s, find(&s, PileType::Hand, CardId::Restlessness));
    go(&mut s, CardId::Restlessness);
    assert_eq!((count_in(&s, PileType::Hand, STRIKE), en(&s)), (0, 20 - c));
    assert_eq!(kws(CardId::Restlessness, 0), Keywords::RETAIN);
}

#[test]
fn rip_and_tear_hits_random_enemies_twice() {
    assert_eq!(dealt(CardId::RipAndTear, 0), 14);
    assert_eq!(dealt(CardId::RipAndTear, 1), 18);
    let mut s = duo(CardId::RipAndTear, 0);
    let (a, b) = (enemy(&s, 0), enemy(&s, 1));
    let total = hp(&s, a) + hp(&s, b);
    let before = rng_counter(&s, Stream::CombatTargets);
    go(&mut s, CardId::RipAndTear);
    assert_eq!(total - hp(&s, a) - hp(&s, b), 14);
    assert_eq!(rng_counter(&s, Stream::CombatTargets) - before, 2, "one target roll per hit");
}
