// PORT-STATUS: done
//! `Chandelier` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Chandelier.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Chandelier : RelicModel
// {
//     private const int _energyTurn = 3;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             if (Owner.PlayerCombatState.TurnNumber == 3)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//             InvokeDisplayAmountChanged();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Chandelier;

hooks! { impl Hooks<RelicRef> for Chandelier {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number == 3 {
            let energy = cx.relic_var(RelicId::Chandelier, Var::Energy);
            PlayerCmd::gain_energy(cx, cx.owner(_me), energy)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Chandelier {}
