// PORT-STATUS: done
//! `HauntPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HauntPower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HauntPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner)
//         {
//             IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//             if (hittableEnemies.Count != 0)
//             {
//                 Creature item = Owner.Player.RunState.Rng.CombatTargets.NextItem(hittableEnemies);
//                 await CreatureCmd.Damage(choiceContext, new _003C_003Ez__ReadOnlySingleElementList<Creature>(item), Amount, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HauntPower;

hooks! { impl Hooks<PowerRef> for HauntPower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card is Soul && cardPlay.Card.Owner.Creature == Owner`
        if cx.card(play.card).id == CardId::Soul && cx.owner_creature(play.card) == me.owner {
            let hittable_enemies = cx.hittable_enemies();
            if !hittable_enemies.is_empty() {
                let item = cx.rng(Stream::CombatTargets).next_item(&hittable_enemies).expect("non-empty");
                let amount = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage(cx, &[item], amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for HauntPower {}
