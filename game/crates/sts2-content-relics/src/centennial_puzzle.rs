// PORT-STATUS: stub
//! `CentennialPuzzle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CentennialPuzzle.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterCombatEnd
// Other overrides: Rarity, FlashSfx
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CentennialPuzzle : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         private set
//         {
//             if (_usedThisCombat != value)
//             {
//                 AssertMutable();
//                 _usedThisCombat = value;
//             }
//         }
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (CombatManager.Instance.IsInProgress && target == Owner.Creature && result.UnblockedDamage > 0 && !UsedThisCombat)
//         {
//             Flash();
//             UsedThisCombat = true;
//             for (int i = 0; (decimal)i < DynamicVars.Cards.BaseValue; i++)
//             {
//                 await CardPileCmd.Draw(choiceContext, Owner);
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CentennialPuzzle;

impl Hooks<RelicRef> for CentennialPuzzle {}

impl RelicBehavior for CentennialPuzzle {
    fn ported(&self) -> bool {
        false
    }
}
