// PORT-STATUS: stub
//! `PotionOfDoom` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PotionOfDoom.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PotionOfDoom : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DoomPower>(33m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, Colors.Purple);
//         await PowerCmd.Apply<DoomPower>(choiceContext, target, DynamicVars.Doom.BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PotionOfDoom;

impl Hooks<PotionRef> for PotionOfDoom {}

impl PotionBehavior for PotionOfDoom {
    fn ported(&self) -> bool {
        false
    }
}
