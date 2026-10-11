// PORT-STATUS: stub
//! `SymbioticVirus` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SymbioticVirus.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SymbioticVirus : RelicModel
// {
//     private const string _darknessKey = "Dark";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Dark", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<DarkOrb>()
//     });
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             for (int i = 0; (decimal)i < DynamicVars["Dark"].BaseValue; i++)
//             {
//                 await OrbCmd.Channel<DarkOrb>(new BlockingPlayerChoiceContext(), Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SymbioticVirus;

impl Hooks<RelicRef> for SymbioticVirus {}

impl RelicBehavior for SymbioticVirus {
    fn ported(&self) -> bool {
        false
    }
}
