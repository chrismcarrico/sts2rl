// PORT-STATUS: stub
//! `TuningFork` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TuningFork.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TuningFork : RelicModel
// {
//     private bool _isActivating;
//     private int _skillsPlayed;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return SkillsPlayed;
//             }
//             return DynamicVars.Cards.IntValue;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(10),
//         new BlockVar(7m, ValueProp.Unpowered)
//     });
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
//     public int SkillsPlayed
//     {
//         get
//         {
//             return _skillsPlayed;
//         }
//         private set
//         {
//             AssertMutable();
//             if (_skillsPlayed != value)
//             {
//                 _skillsPlayed = value;
//                 UpdateDisplay();
//             }
//         }
//     }
//     private int SkillsThreshold => DynamicVars.Cards.IntValue;
//     private void UpdateDisplay()
//     {
//         if (IsActivating)
//         {
//             Status = RelicStatus.Normal;
//         }
//         else
//         {
//             Status = ((SkillsPlayed == SkillsThreshold - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public void NotifySkillPlayed()
//     {
//         SkillsPlayed++;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Card.Type == CardType.Skill)
//         {
//             SkillsPlayed++;
//             if (SkillsPlayed >= SkillsThreshold)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//                 SkillsPlayed -= SkillsThreshold;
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

pub struct TuningFork;

impl Hooks<RelicRef> for TuningFork {}

impl RelicBehavior for TuningFork {
    fn ported(&self) -> bool {
        false
    }
}
