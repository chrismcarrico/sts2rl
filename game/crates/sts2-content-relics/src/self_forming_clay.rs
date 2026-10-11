// PORT-STATUS: stub
//! `SelfFormingClay` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SelfFormingClay.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SelfFormingClay : RelicModel
// {
//     private const string _blockNextTurnKey = "BlockNextTurn";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("BlockNextTurn", 3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (CombatManager.Instance.IsInProgress && target == Owner.Creature && result.UnblockedDamage > 0)
//         {
//             await PowerCmd.Apply<SelfFormingClayPower>(choiceContext, Owner.Creature, DynamicVars["BlockNextTurn"].BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SelfFormingClay;

impl Hooks<RelicRef> for SelfFormingClay {}

impl RelicBehavior for SelfFormingClay {
    fn ported(&self) -> bool {
        false
    }
}
