// PORT-STATUS: done
//! `ForegoneConclusionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ForegoneConclusionPower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ForegoneConclusionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             await CardPileCmd.ShuffleIfNecessary(choiceContext, Owner.Player);
//             await CardPileCmd.Add(await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner.Player), Owner.Player, new CardSelectorPrefs(SelectionScreenPrompt, Amount)), PileType.Hand);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ForegoneConclusionPower;

hooks! { impl Hooks<PowerRef> for ForegoneConclusionPower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, _player: PlayerId) -> R {
        if cx.creature(me.owner).is_player {
            CardPileCmd::shuffle_if_necessary(cx, PlayerId::SOLO)?;
            let amount = cx.power(me).amount;
            let sel = CardSelectCmd::from_combat_pile(cx, PlayerId::SOLO, PileType::Draw, Prefs::source(amount), None)?;
            CardPileCmd::add_many(cx, &sel, PileType::Hand, CardPilePosition::Bottom, None)?;
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ForegoneConclusionPower {}
