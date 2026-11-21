// PORT-STATUS: done
//! `PaelsTears` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsTears.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd, AfterSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsTears : RelicModel
// {
//     private bool _hadLeftoverEnergy;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private bool HadLeftoverEnergy
//     {
//         get
//         {
//             return _hadLeftoverEnergy;
//         }
//         set
//         {
//             AssertMutable();
//             _hadLeftoverEnergy = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         HadLeftoverEnergy = Owner.PlayerCombatState.Energy > 0;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && HadLeftoverEnergy)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         HadLeftoverEnergy = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsTears;

/// `_hadLeftoverEnergy`
const HAD_LEFTOVER_ENERGY: usize = 0;

hooks! { impl Hooks<RelicRef> for PaelsTears {
    fn before_side_turn_end(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        // MP: `Owner.PlayerCombatState.Energy`
        let v = (cx.pc(cx.owner(me)).energy > 0) as i32;
        cx.relic_mut(me).unwrap().state[HAD_LEFTOVER_ENERGY] = v;
        Ok(())
    }
    fn after_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(me)) && cx.relic(me).unwrap().state[HAD_LEFTOVER_ENERGY] != 0 {
            PlayerCmd::gain_energy(cx, cx.owner(me), cx.relic_var(RelicId::PaelsTears, Var::Energy))?;
        }
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[HAD_LEFTOVER_ENERGY] = 0;
        Ok(())
    }
}}

impl RelicBehavior for PaelsTears {}
