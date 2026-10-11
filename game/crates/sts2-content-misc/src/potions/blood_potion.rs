// PORT-STATUS: stub
//! `BloodPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BloodPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BloodPotion : PotionModel
// {
//     private const string _healPercentKey = "HealPercent";
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.AnyTime;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("HealPercent", 20m));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, Colors.Red);
//         await CreatureCmd.Heal(target, (decimal)target.MaxHp * DynamicVars["HealPercent"].BaseValue / 100m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BloodPotion;

impl Hooks<PotionRef> for BloodPotion {}

impl PotionBehavior for BloodPotion {
    fn ported(&self) -> bool {
        false
    }
}
