// PORT-STATUS: done
//! `Sai` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Sai.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Sai : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Unpowered));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_b::var_props;

pub struct Sai;

hooks! { impl Hooks<RelicRef> for Sai {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) {
            let amount = cx.relic_var(RelicId::Sai, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), amount, var_props(RelicId::Sai, Var::Block), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Sai {}
