// PORT-STATUS: done
//! `DivineDestiny` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DivineDestiny.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DivineDestiny : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(6));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DivineDestiny;

hooks! { impl Hooks<RelicRef> for DivineDestiny {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let stars = cx.relic_var(RelicId::DivineDestiny, Var::Stars);
            PlayerCmd::gain_stars(cx, cx.owner(_me), stars)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for DivineDestiny {}
