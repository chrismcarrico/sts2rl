// PORT-STATUS: done
//! `SealOfGold` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SealOfGold.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SealOfGold : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new GoldVar(5)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.Gold >= DynamicVars.Gold.IntValue)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SealOfGold;

hooks! { impl Hooks<RelicRef> for SealOfGold {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let gold = cx.relic_var(RelicId::SealOfGold, Var::Gold).trunc_i32();
        // MP: `Owner` is the relic holder, not the first player
        if participants.contains(&cx.owner_creature(_me)) && cx.player(cx.owner(_me)).gold >= gold {
            PlayerCmd::gain_energy(cx, cx.owner(_me), cx.relic_var(RelicId::SealOfGold, Var::Energy))?;
            PlayerCmd::lose_gold(cx, cx.owner(_me), Dec::from_i32(gold))?;
        }
        Ok(())
    }
}}

impl RelicBehavior for SealOfGold {}
