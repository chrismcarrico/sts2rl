// PORT-STATUS: done
//! `SurroundedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SurroundedPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, BeforeCardPlayed, BeforePotionUsed, AfterDeath
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SurroundedPower : PowerModel
// {
//     public enum Direction
//     {
//         Right,
//         Left
//     }
//     private const string _kaiserCrabDirectionCustomTrackName = "kaiser_crab_direction";
//     private Direction _facing;
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public Direction Facing
//     {
//         get
//         {
//             return _facing;
//         }
//         private set
//         {
//             AssertMutable();
//             _facing = value;
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (dealer == null)
//         {
//             return 1m;
//         }
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         switch (Facing)
//         {
//         case Direction.Right:
//             if (!dealer.HasPower<BackAttackLeftPower>())
//             {
//                 return 1m;
//             }
//             break;
//         case Direction.Left:
//             if (!dealer.HasPower<BackAttackRightPower>())
//             {
//                 return 1m;
//             }
//             break;
//         }
//         return 1.5m;
//     }
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Target != null && cardPlay.Card.Owner == Owner.Player)
//         {
//             await UpdateDirection(cardPlay.Target);
//         }
//     }
//     public override async Task BeforePotionUsed(PotionModel potion, Creature? target)
//     {
//         if (CombatManager.Instance.IsInProgress && target != null && potion.Owner == Owner.Player)
//         {
//             await UpdateDirection(target);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature.Side != Owner.Side)
//         {
//             IReadOnlyList<Creature> hittableEnemies = Owner.CombatState.HittableEnemies;
//             if (hittableEnemies.Count != 0 && (hittableEnemies.All((Creature e) => e.HasPower<BackAttackLeftPower>()) || hittableEnemies.All((Creature e) => e.HasPower<BackAttackRightPower>())))
//             {
//                 await UpdateDirection(hittableEnemies[0]);
//             }
//         }
//     }
//     private async Task UpdateDirection(Creature target)
//     {
//         switch (Facing)
//         {
//         case Direction.Right:
//             if (target.HasPower<BackAttackLeftPower>())
//             {
//                 await FaceDirection(Direction.Left);
//             }
//             break;
//         case Direction.Left:
//             if (target.HasPower<BackAttackRightPower>())
//             {
//                 await FaceDirection(Direction.Right);
//             }
//             break;
//         }
//     }
//     private async Task FaceDirection(Direction direction)
//     {
//         Facing = direction;
//         Creature owner = Owner;
//         IReadOnlyList<Creature> pets = Owner.Pets;
//         int num = 0;
//         Creature[] array = new Creature[1 + pets.Count];
//         array[num] = owner;
//         num++;
//         foreach (Creature item in pets)
//         {
//             array[num] = item;
//             num++;
//         }
//         IEnumerable<Creature> source = new _003C_003Ez__ReadOnlyArray<Creature>(array);
//         IEnumerable<Node2D> enumerable = source.Select((Creature c) => NCombatRoom.Instance?.GetCreatureNode(c)?.Body);
//         foreach (Node2D item2 in enumerable)
//         {
//             await FlipScale(item2);
//         }
//         if (LocalContext.GetMe(Owner.CombatState) == Owner.Player)
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("kaiser_crab_direction", (Facing == Direction.Left) ? 1 : 2);
//         }
//     }
//     private Task FlipScale(Node2D? body)
//     {
//         if (body == null)
//         {
//             return Task.CompletedTask;
//         }
//         float x = body.Scale.X;
//         if ((Facing == Direction.Right && x < 0f) || (Facing == Direction.Left && x > 0f))
//         {
//             body.Scale *= new Vector2(-1f, 1f);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SurroundedPower;

/// `_facing` (`Direction`): 0 = `Right` (the default), 1 = `Left`.
pub const FACING: usize = 0;
const RIGHT: i32 = 0;
const LEFT: i32 = 1;

hooks! { impl Hooks<PowerRef> for SurroundedPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, _props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        let Some(dealer) = dealer else { return Dec::ONE };
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        match g.power(me).data[FACING] {
            RIGHT => {
                if !g.has_power(dealer, PowerId::BackAttackLeftPower) {
                    return Dec::ONE;
                }
            }
            LEFT => {
                if !g.has_power(dealer, PowerId::BackAttackRightPower) {
                    return Dec::ONE;
                }
            }
            _ => {}
        }
        dec!(1.5)
    }

    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Target != null && cardPlay.Card.Owner == Owner.Player)`
        if let Some(target) = play.target {
            if cx.player_of(me.owner) == Some(cx.card(play.card).owner) {
                update_direction(cx, me, target);
            }
        }
        Ok(())
    }

    fn before_potion_used(&self, cx: &mut Cx, me: PowerRef, potion: PotionRef, _potion_id: PotionId, target: Option<CreatureId>) -> R {
        // MP: `if (IsInProgress && target != null && potion.Owner == Owner.Player)`
        if hook::in_progress(cx.g) {
            if let Some(target) = target {
                if cx.player_of(me.owner).is_some() && cx.player_of(me.owner) == cx.owner_of(potion) {
                    update_direction(cx, me, target);
                }
            }
        }
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && cx.creature(creature).side != cx.creature(me.owner).side {
            let hittable_enemies = cx.hittable_enemies();
            if !hittable_enemies.is_empty()
                && (hittable_enemies.iter().all(|&e| cx.has_power(e, PowerId::BackAttackLeftPower))
                    || hittable_enemies.iter().all(|&e| cx.has_power(e, PowerId::BackAttackRightPower)))
            {
                update_direction(cx, me, hittable_enemies[0]);
            }
        }
        Ok(())
    }
}}

/// `UpdateDirection(target)`; `FaceDirection` only sets `Facing` (the rest flips nodes and music).
// MP-OK: `LocalContext.GetMe(Owner.CombatState) == Owner.Player` in FaceDirection: music parameter only.
fn update_direction(cx: &mut Cx, me: PowerRef, target: CreatureId) {
    match cx.power(me).data[FACING] {
        RIGHT => {
            if cx.has_power(target, PowerId::BackAttackLeftPower) {
                cx.power_mut(me).data[FACING] = LEFT;
            }
        }
        LEFT => {
            if cx.has_power(target, PowerId::BackAttackRightPower) {
                cx.power_mut(me).data[FACING] = RIGHT;
            }
        }
        _ => {}
    }
}

impl PowerBehavior for SurroundedPower {}
