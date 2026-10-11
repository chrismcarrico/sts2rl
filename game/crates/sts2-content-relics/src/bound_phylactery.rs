// PORT-STATUS: stub
//! `BoundPhylactery` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoundPhylactery.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterEnergyResetLate
// Other overrides: Rarity, SpawnsPets
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoundPhylactery : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     public override bool SpawnsPets => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     public override async Task BeforeCombatStart()
//     {
//         await SummonPet();
//     }
//     public override async Task AfterEnergyResetLate(Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber != 1)
//         {
//             await SummonPet();
//         }
//     }
//     private async Task SummonPet()
//     {
//         await OstyCmd.Summon(new ThrowingPlayerChoiceContext(), Owner, DynamicVars.Summon.BaseValue, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoundPhylactery;

impl Hooks<RelicRef> for BoundPhylactery {}

impl RelicBehavior for BoundPhylactery {
    fn ported(&self) -> bool {
        false
    }
}
