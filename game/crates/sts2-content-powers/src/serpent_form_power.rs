// PORT-STATUS: done
//! `SerpentFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SerpentFormPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SerpentFormPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var damage) && damage > 0)
//         {
//             await Cmd.CustomScaledWait(0.1f, 0.2f);
//             Creature creature = Owner.Player.RunState.Rng.CombatTargets.NextItem(Owner.CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 VfxCmd.PlayOnCreatureCenter(creature, "vfx/vfx_attack_blunt");
//                 await CreatureCmd.Damage(choiceContext, creature, damage, ValueProp.Unpowered, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// `Data.amountsForPlayedCards` (`Dictionary<CardModel, int>`) lives in `PowerInst::cards`.

pub struct SerpentFormPower;

hooks! { impl Hooks<PowerRef> for SerpentFormPower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if Some(cx.card(play.card).owner) != cx.owner_of(me) {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let amount = cx.power(me).amount;
        cx.power_mut(me).cards.push((play.card, amount));
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner.Player && amountsForPlayedCards.Remove(..) && damage > 0`
        if Some(cx.card(play.card).owner) == cx.owner_of(me) {
            if let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
                let (_, damage) = cx.power_mut(me).cards.remove(i);
                if damage > 0 {
                    let enemies = cx.hittable_enemies();
                    if let Some(creature) = cx.rng(Stream::CombatTargets).next_item(&enemies) {
                        CreatureCmd::damage_one(cx, creature, Dec::from_i32(damage), ValueProp::UNPOWERED, Some(me.owner), None)?;
                    }
                }
            }
        }
        Ok(())
    }

}}

impl PowerBehavior for SerpentFormPower {}
