// PORT-STATUS: done
//! `FakeHappyFlower` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeHappyFlower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeHappyFlower : RelicModel
// {
//     private const string _turnsKey = "Turns";
//     private bool _isActivating;
//     private int _turnsSeen;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return TurnsSeen;
//             }
//             return DynamicVars["Turns"].IntValue;
//         }
//     }
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new DynamicVar("Turns", 5m)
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
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int TurnsSeen
//     {
//         get
//         {
//             return _turnsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _turnsSeen = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             TurnsSeen = (TurnsSeen + 1) % DynamicVars["Turns"].IntValue;
//             Status = ((TurnsSeen == DynamicVars["Turns"].IntValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//             if (TurnsSeen == 0)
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
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeHappyFlower;

/// `TurnsSeen` (`[SavedProperty]`)
pub const TURNS_SEEN: usize = 0;

// DROPPED: IsActivating / DoActivateVisuals: display only.
// DROPPED(AfterCombatEnd): sets `Status` only.

hooks! { impl Hooks<RelicRef> for FakeHappyFlower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(me)) {
            let turns = cx.relic_var(RelicId::FakeHappyFlower, Var::Turns).trunc_i32();
            let seen = (cx.relic(me).expect("relic").state[TURNS_SEEN] + 1) % turns;
            cx.relic_mut(me).expect("relic").state[TURNS_SEEN] = seen;
            if seen == 0 {
                PlayerCmd::gain_energy(cx, cx.owner(me), cx.relic_var(RelicId::FakeHappyFlower, Var::Energy))?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for FakeHappyFlower {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me)?.state[TURNS_SEEN])
    }
}
