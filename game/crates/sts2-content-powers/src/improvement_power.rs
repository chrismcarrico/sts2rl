// PORT-STATUS: done
//! `ImprovementPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ImprovementPower.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ImprovementPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         List<CardModel> list = PileType.Deck.GetPile(Owner.Player).Cards.Where((CardModel c) => c.IsUpgradable).ToList();
//         for (int num = 0; num < Amount; num++)
//         {
//             if (list.Count == 0)
//             {
//                 break;
//             }
//             CardModel cardModel = Owner.Player.RunState.Rng.CombatCardSelection.NextItem(list);
//             list.Remove(cardModel);
//             CardCmd.Upgrade(cardModel);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ImprovementPower;

hooks! { impl Hooks<PowerRef> for ImprovementPower {
    fn after_combat_end(&self, cx: &mut Cx, me: PowerRef, _room: &RoomInfo) -> R {
        // MP: `GetPile(Owner.Player)`: the power's owner's deck.
        let Some(owner) = cx.player_of(me.owner) else { return Ok(()) };
        let mut list: Vec<CardUid> = cx.players[owner.idx()].deck.iter().copied().filter(|&c| cx.card(c).is_upgradable()).collect();
        let mut num = 0;
        while num < cx.power(me).amount {
            if list.is_empty() {
                break;
            }
            let card_model = cx.rng(Stream::CombatCardSelection).next_item(&list).expect("non-empty");
            list.retain(|c| *c != card_model);
            CardCmd::upgrade(cx.g, card_model);
            num += 1;
        }
        Ok(())
    }
}}

impl PowerBehavior for ImprovementPower {}
