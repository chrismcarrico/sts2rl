// PORT-STATUS: done
//! `StratagemPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/StratagemPower.cs`
//
// Hooks overridden in C#: AfterShuffle
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class StratagemPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterShuffle(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player != Owner.Player)
//         {
//             return;
//         }
//         Flash();
//         foreach (CardModel item in await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner.Player), Owner.Player, new CardSelectorPrefs(SelectionScreenPrompt, Amount)))
//         {
//             await CardPileCmd.Add(item, PileType.Hand);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StratagemPower;

hooks! { impl Hooks<PowerRef> for StratagemPower {
    fn after_shuffle(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player != Owner.Player) return;`
        if cx.player_of(me.owner) != Some(player) {
            return Ok(());
        }
        let prefs = Prefs::source(cx.power(me).amount);
        for item in CardSelectCmd::from_combat_pile(cx, player, PileType::Draw, prefs, None)? {
            CardPileCmd::add_to(cx, item, PileType::Hand)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for StratagemPower {}
