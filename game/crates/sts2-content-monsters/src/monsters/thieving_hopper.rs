// PORT-STATUS: done
//! `ThievingHopper` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/ThievingHopper.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, AttackSfx, DeathSfx, TakeDamageSfxType, TakeDamageSfx, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class ThievingHopper : MonsterModel
// {
//     private static readonly Func<CardModel, bool>[] _stealPriorities = new Func<CardModel, bool>[4]
//     {
//         (CardModel c) => !(c.Enchantment is Imbued) && c.Rarity == CardRarity.Uncommon,
//         (CardModel c) =>
//         {
//             bool flag = !(c.Enchantment is Imbued);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 bool flag3;
//                 switch (c.Rarity)
//                 {
//                 case CardRarity.Common:
//                 case CardRarity.Rare:
//                 case CardRarity.Event:
//                     flag3 = true;
//                     break;
//                 default:
//                     flag3 = false;
//                     break;
//                 }
//                 flag2 = flag3;
//             }
//             return flag2;
//         },
//         (CardModel c) =>
//         {
//             bool flag = !(c.Enchantment is Imbued);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 CardRarity rarity = c.Rarity;
//                 bool flag3 = ((rarity == CardRarity.Basic || rarity == CardRarity.Quest) ? true : false);
//                 flag2 = flag3;
//             }
//             return flag2;
//         },
//         (CardModel c) => c.Rarity == CardRarity.Ancient || c.Enchantment is Imbued
//     };
//     public const string stunTrigger = "StunTrigger";
//     private bool _isHovering;
//     private const string _fleeTrigger = "Flee";
//     private const string _hoverTrigger = "Hover";
//     private const string _stealTrigger = "Steal";
//     private const string _escapeMoveId = "ESCAPE_MOVE";
//     private const string _stealSfx = "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_steal";
//     private const string _takeOffSfx = "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_take_off";
//     public const string hoverLoop = "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hover_loop";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 84, 79);
//     public override int MaxInitialHp => MinInitialHp;
//     public bool IsHovering
//     {
//         get
//         {
//             return _isHovering;
//         }
//         set
//         {
//             AssertMutable();
//             _isHovering = value;
//         }
//     }
//     protected override string AttackSfx
//     {
//         get
//         {
//             if (!IsHovering)
//             {
//                 return "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_attack";
//             }
//             return "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_attack_hover";
//         }
//     }
//     private string FleeSfx
//     {
//         get
//         {
//             if (!IsHovering)
//             {
//                 return "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_flee";
//             }
//             return "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_flee_hover";
//         }
//     }
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     public override string TakeDamageSfx
//     {
//         get
//         {
//             if (!IsHovering)
//             {
//                 return base.TakeDamageSfx;
//             }
//             return "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hurt_hover";
//         }
//     }
//     private int TheftDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 19, 17);
//     private int HatTrickDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 23, 21);
//     private int NabDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<EscapeArtistPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hover_loop");
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("THIEVERY_MOVE", ThieveryMove, new SingleAttackIntent(TheftDamage), new CardDebuffIntent());
//         MoveState moveState2 = new MoveState("NAB_MOVE", NabMove, new SingleAttackIntent(NabDamage));
//         MoveState moveState3 = new MoveState("HAT_TRICK_MOVE", HatTrickMove, new SingleAttackIntent(HatTrickDamage));
//         MoveState moveState4 = new MoveState("FLUTTER_MOVE", FlutterMove, new BuffIntent());
//         MoveState moveState5 = new MoveState("ESCAPE_MOVE", EscapeMove, new EscapeIntent());
//         moveState.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState5;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ThieveryMove(IReadOnlyList<Creature> targets)
//     {
//         NCreature creatureNode = NCombatRoom.Instance?.GetCreatureNode(Creature);
//         if (creatureNode != null)
//         {
//             Creature creature = LocalContext.GetMe(targets) ?? targets.First();
//             NCreature creatureNode2 = creature.GetCreatureNode();
//             Node2D specialNode = creatureNode.GetSpecialNode<Node2D>("Visuals/SpineBoneNode");
//             if (specialNode != null && creatureNode2 != null)
//             {
//                 specialNode.Position = Vector2.Right * (creatureNode2.GlobalPosition.X - creatureNode.GlobalPosition.X);
//             }
//         }
//         await CreatureCmd.TriggerAnim(Creature, "Steal", 0.25f);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_steal");
//         List<CardModel> cardsToSteal = new List<CardModel>();
//         foreach (Creature target in targets)
//         {
//             if (target.IsDead)
//             {
//                 continue;
//             }
//             List<CardModel> list = (from c in CardPile.GetCards(target.Player ?? target.PetOwner, PileType.Draw, PileType.Discard)
//                 where c.DeckVersion != null
//                 select c).ToList();
//             IEnumerable<CardModel> enumerable = list;
//             Func<CardModel, bool>[] stealPriorities = _stealPriorities;
//             foreach (Func<CardModel, bool> predicate in stealPriorities)
//             {
//                 IEnumerable<CardModel> enumerable2 = list.Where(predicate);
//                 if (enumerable2.Any())
//                 {
//                     enumerable = enumerable2;
//                     break;
//                 }
//             }
//             if (enumerable.Any())
//             {
//                 CardModel cardToSteal = RunRng.CombatCardGeneration.NextItem(enumerable);
//                 await CardPileCmd.RemoveFromCombat(cardToSteal);
//                 cardsToSteal.Add(cardToSteal);
//             }
//         }
//         await Cmd.Wait(0.6f);
//         foreach (CardModel item in cardsToSteal)
//         {
//             if (creatureNode != null && LocalContext.IsMine(item))
//             {
//                 Marker2D specialNode2 = creatureNode.GetSpecialNode<Marker2D>("%StolenCardPos");
//                 if (specialNode2 != null)
//                 {
//                     NCard nCard = NCard.Create(item);
//                     specialNode2.AddChildSafely(nCard);
//                     nCard.Position += nCard.Size * 0.5f;
//                     nCard.UpdateVisuals(PileType.Deck, CardPreviewMode.Normal);
//                 }
//             }
//             SwipePower swipe = (SwipePower)ModelDb.Power<SwipePower>().ToMutable();
//             await swipe.Steal(item);
//             await PowerCmd.Apply(new ThrowingPlayerChoiceContext(), swipe, Creature, 1m, Creature, null);
//         }
//         await DamageCmd.Attack(TheftDamage).FromMonster(this).WithNoAttackerAnim()
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task NabMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(NabDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task HatTrickMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HatTrickDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task FlutterMove(IReadOnlyList<Creature> targets)
//     {
//         IsHovering = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_take_off");
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hover_loop");
//         await CreatureCmd.TriggerAnim(Creature, "Hover", 0f);
//         await Cmd.Wait(1.25f);
//         await PowerCmd.Apply<FlutterPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//     }
//     private async Task EscapeMove(IReadOnlyList<Creature> targets)
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Creature)?.ToggleIsInteractable(on: false);
//         SfxCmd.Play(FleeSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Flee", 0.85f);
//         if (IsHovering)
//         {
//             SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/thieving_hopper/thieving_hopper_hover_loop");
//             IsHovering = false;
//         }
//         await Cmd.Wait(1.5f);
//         await CreatureCmd.Escape(Creature);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true)
//         {
//             BoundsContainer = "GroundedBounds"
//         };
//         AnimState state = new AnimState("flee");
//         AnimState state2 = new AnimState("flee_hover");
//         AnimState animState2 = new AnimState("hurt");
//         AnimState animState3 = new AnimState("hurt_hover");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("attack_hover");
//         AnimState state3 = new AnimState("die");
//         AnimState animState6 = new AnimState("take_off");
//         AnimState nextState = new AnimState("hover_loop", isLooping: true)
//         {
//             BoundsContainer = "FlyingBounds"
//         };
//         AnimState animState7 = new AnimState("steal");
//         animState6.NextState = nextState;
//         animState7.NextState = animState;
//         animState2.NextState = animState;
//         animState3.NextState = nextState;
//         animState4.NextState = animState;
//         animState5.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("StunTrigger", animState);
//         creatureAnimator.AddAnyState("Hover", animState6);
//         creatureAnimator.AddAnyState("Steal", animState7);
//         creatureAnimator.AddAnyState("Dead", state3);
//         creatureAnimator.AddAnyState("Hit", animState3, () => IsHovering);
//         creatureAnimator.AddAnyState("Hit", animState2, () => !IsHovering);
//         creatureAnimator.AddAnyState("Attack", animState5, () => IsHovering);
//         creatureAnimator.AddAnyState("Attack", animState4, () => !IsHovering);
//         creatureAnimator.AddAnyState("Flee", state2, () => IsHovering);
//         creatureAnimator.AddAnyState("Flee", state, () => !IsHovering);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct ThievingHopper;

/// `_isHovering` (also cleared by `FlutterPower`).
pub use sts2_core::shared::hive::THIEVING_HOPPER_IS_HOVERING as IS_HOVERING;

const THEFT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 19, 17);
const HAT_TRICK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 23, 21);
const NAB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);

impl Hooks<CreatureId> for ThievingHopper {}

fn is_imbued(c: &CardInst) -> bool {
    c.enchant.as_ref().is_some_and(|e| e.id == EnchantmentId::Imbued)
}

/// `_stealPriorities`
const STEAL_PRIORITIES: [fn(&CardInst) -> bool; 4] = [
    |c| !is_imbued(c) && c.rarity() == CardRarity::Uncommon,
    |c| !is_imbued(c) && matches!(c.rarity(), CardRarity::Common | CardRarity::Rare | CardRarity::Event),
    |c| !is_imbued(c) && matches!(c.rarity(), CardRarity::Basic | CardRarity::Quest),
    |c| c.rarity() == CardRarity::Ancient || is_imbued(c),
];

impl MonsterBehavior for ThievingHopper {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let thievery = b.mv("THIEVERY_MOVE", thievery_move, vec![Intent::SingleAttack(THEFT_DAMAGE.into()), Intent::CardDebuff]);
            let nab = b.mv("NAB_MOVE", nab_move, vec![Intent::SingleAttack(NAB_DAMAGE.into())]);
            let hat_trick = b.mv("HAT_TRICK_MOVE", hat_trick_move, vec![Intent::SingleAttack(HAT_TRICK_DAMAGE.into())]);
            let flutter = b.mv("FLUTTER_MOVE", flutter_move, vec![Intent::Buff]);
            let escape = b.mv("ESCAPE_MOVE", escape_move, vec![Intent::Escape]);
            b.follow(thievery, flutter);
            b.follow(flutter, hat_trick);
            b.follow(hat_trick, nab);
            b.follow(nab, escape);
            b.follow(escape, escape);
            b.initial(thievery);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::EscapeArtistPower, me, dec!(5), Some(me), None)?;
        Ok(())
    }
    // DROPPED: BeforeRemovedFromRoom: stops the hover SFX loop.
}

fn thievery_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    // MP-OK: `LocalContext.GetMe(targets) ?? targets.First()` only aims a bone node at a creature.
    let mut cards_to_steal: Vec<CardUid> = Vec::new();
    for &target in targets {
        if cx.is_dead(target) {
            continue;
        }
        // `CardPile.GetCards(target.Player ?? target.PetOwner, PileType.Draw, PileType.Discard).Where(c => c.DeckVersion != null)`
        // MP: the target's own piles.
        let player = cx.controller_of(target).expect("a move target is a player or a pet");
        let pc = cx.pc(player);
        let list: Vec<CardUid> = pc.draw.iter().chain(pc.discard.iter()).copied().filter(|&c| cx.card(c).deck_version.is_some()).collect();
        let mut enumerable: Vec<CardUid> = list.clone();
        for predicate in STEAL_PRIORITIES {
            let enumerable2: Vec<CardUid> = list.iter().copied().filter(|&c| predicate(cx.card(c))).collect();
            if !enumerable2.is_empty() {
                enumerable = enumerable2;
                break;
            }
        }
        if !enumerable.is_empty() {
            let card_to_steal = cx.rng(Stream::CombatCardGeneration).next_item(&enumerable).expect("non-empty");
            CardPileCmd::remove_from_combat(cx, &[card_to_steal])?;
            cards_to_steal.push(card_to_steal);
        }
    }
    for item in cards_to_steal {
        // MP-OK: `if (creatureNode != null && LocalContext.IsMine(item))`: shows the stolen card node only.
        // `(SwipePower)ModelDb.Power<SwipePower>().ToMutable()`
        let swipe = PowerCmd::new_instance(cx.g, PowerId::SwipePower, me);
        // `swipe.Steal(item)`: the deck copy leaves the deck but stays allocated so it can be returned.
        shared::swipe::steal(cx, swipe, item)?;
        PowerCmd::apply_instance(cx, swipe, me, Dec::ONE, Some(me), None)?;
    }
    multi_attack(cx, me, cx.asc(THEFT_DAMAGE), 1)
}

fn nab_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(NAB_DAMAGE), 1)
}

fn hat_trick_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(HAT_TRICK_DAMAGE), 1)
}

fn flutter_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_HOVERING] = 1;
    PowerCmd::apply(cx, PowerId::FlutterPower, me, dec!(5), Some(me), None)?;
    Ok(())
}

fn escape_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    if cx.monster(me).state[IS_HOVERING] != 0 {
        cx.monster_mut(me).state[IS_HOVERING] = 0;
    }
    CreatureCmd::escape(cx, me)
}
