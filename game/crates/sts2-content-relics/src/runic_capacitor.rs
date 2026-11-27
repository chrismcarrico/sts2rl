// PORT-STATUS: done
//! `RunicCapacitor` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RunicCapacitor.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RunicCapacitor : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(3));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await OrbCmd.AddSlots(Owner, DynamicVars.Repeat.IntValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RunicCapacitor;

hooks! { impl Hooks<RelicRef> for RunicCapacitor {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let amount = cx.relic_var(RelicId::RunicCapacitor, Var::Repeat).trunc_i32();
            OrbCmd::add_slots(cx, cx.owner(_me), amount)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RunicCapacitor {}
