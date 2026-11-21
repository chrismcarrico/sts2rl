// PORT-STATUS: done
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

/// `SkillsPlayed` (`[SavedProperty]`)
pub const SKILLS_PLAYED: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.
// `NotifySkillPlayed()` is `state[SKILLS_PLAYED] += 1` for callers in other classes.

hooks! { impl Hooks<RelicRef> for TuningFork {
    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(me) && cx.card(play.card).ty() == CardType::Skill {
            cx.relic_mut(me).unwrap().state[SKILLS_PLAYED] += 1;
            let skills_threshold = cx.relic_var(RelicId::TuningFork, Var::Cards).trunc_i32();
            if cx.relic(me).unwrap().state[SKILLS_PLAYED] >= skills_threshold {
                let block = cx.relic_var(RelicId::TuningFork, Var::Block);
                CreatureCmd::gain_block(cx, cx.owner_creature(me), block, ValueProp::UNPOWERED, None)?;
                cx.relic_mut(me).unwrap().state[SKILLS_PLAYED] -= skills_threshold;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for TuningFork {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[SKILLS_PLAYED])
    }
}
