// PORT-STATUS: done
//! `LunarPastry` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LunarPastry.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LunarPastry : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(1));
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LunarPastry;

hooks! { impl Hooks<RelicRef> for LunarPastry {
    fn after_side_turn_end(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) {
            PlayerCmd::gain_stars(cx, cx.owner(_me), cx.relic_var(RelicId::LunarPastry, Var::Stars))?;
        }
        Ok(())
    }
}}

impl RelicBehavior for LunarPastry {}
