// PORT-STATUS: done
//! `Nunchaku` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Nunchaku.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Nunchaku : RelicModel
// {
//     private bool _isActivating;
//     private int _attacksPlayed;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return AttacksPlayed % DynamicVars.Cards.IntValue;
//             }
//             return DynamicVars.Cards.IntValue;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(10),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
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
//     public int AttacksPlayed
//     {
//         get
//         {
//             return _attacksPlayed;
//         }
//         set
//         {
//             AssertMutable();
//             _attacksPlayed = value;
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
//             Status = ((AttacksPlayed % intValue == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Card.Type == CardType.Attack)
//         {
//             AttacksPlayed++;
//             int intValue = DynamicVars.Cards.IntValue;
//             if (CombatManager.Instance.IsInProgress && AttacksPlayed % intValue == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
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

pub struct Nunchaku;

/// `AttacksPlayed` (`[SavedProperty]`)
const ATTACKS_PLAYED: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.

hooks! { impl Hooks<RelicRef> for Nunchaku {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(me) && cx.card(play.card).ty() == CardType::Attack {
            cx.relic_mut(me).unwrap().state[ATTACKS_PLAYED] += 1;
            let int_value = cx.relic_var(RelicId::Nunchaku, Var::Cards).trunc_i32();
            if hook::in_progress(cx.g) && cx.relic(me).unwrap().state[ATTACKS_PLAYED] % int_value == 0 {
                let energy = cx.relic_var(RelicId::Nunchaku, Var::Energy);
                PlayerCmd::gain_energy(cx, cx.owner(me), energy)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for Nunchaku {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[ATTACKS_PLAYED] % g.relic_var(RelicId::Nunchaku, Var::Cards).trunc_i32())
    }
}
