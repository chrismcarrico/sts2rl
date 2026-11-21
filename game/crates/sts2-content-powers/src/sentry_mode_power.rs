// PORT-STATUS: done
//! `SentryModePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SentryModePower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SentryModePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<SweepingGaze>());
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             for (int i = 0; i < Amount; i++)
//             {
//                 CardModel card = combatState.CreateCard<SweepingGaze>(Owner.Player);
//                 await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Hand, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SentryModePower;

hooks! { impl Hooks<PowerRef> for SentryModePower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.player_of(me.owner) == Some(player) {
            for _ in 0..cx.power(me).amount {
                let card = combat::create_card(cx.g, player, CardId::SweepingGaze);
                CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Hand, true, CardPilePosition::Bottom)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for SentryModePower {}
