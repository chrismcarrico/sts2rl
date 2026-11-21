// PORT-STATUS: done
//! `IronClub` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/IronClub.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity, FlashSfx, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class IronClub : RelicModel
// {
//     private bool _isActivating;
//     private int _cardsPlayed;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CardsPlayed % DynamicVars.Cards.IntValue;
//             }
//             return DynamicVars.Cards.IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             UpdateDisplay();
//         }
//     }
//     [SavedProperty]
//     public int CardsPlayed
//     {
//         get
//         {
//             return _cardsPlayed;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsPlayed = value;
//             UpdateDisplay();
//         }
//     }
//     private void UpdateDisplay()
//     {
//         if (IsActivating)
//         {
//             Status = RelicStatus.Normal;
//         }
//         else
//         {
//             int intValue = DynamicVars.Cards.IntValue;
//             Status = ((CardsPlayed % intValue == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner)
//         {
//             CardsPlayed++;
//             int intValue = DynamicVars.Cards.IntValue;
//             if (CombatManager.Instance.IsInProgress && CardsPlayed % intValue == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CardPileCmd.Draw(choiceContext, 1m, Owner);
//             }
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IronClub;

/// `CardsPlayed` (`[SavedProperty]`)
pub const CARDS_PLAYED: usize = 0;

// DROPPED: IsActivating / DoActivateVisuals: display only.

hooks! { impl Hooks<RelicRef> for IronClub {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner)`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[CARDS_PLAYED] += 1;
        let played = cx.relic(me).expect("relic").state[CARDS_PLAYED];
        let cards = cx.relic_var(RelicId::IronClub, Var::Cards).trunc_i32();
        if hook::in_progress(cx.g) && played % cards == 0 {
            CardPileCmd::draw(cx, cx.owner(me), Dec::ONE, false)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for IronClub {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me)?.state[CARDS_PLAYED] % g.relic_var(RelicId::IronClub, Var::Cards).trunc_i32())
    }
}
