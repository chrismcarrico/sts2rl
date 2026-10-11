// PORT-STATUS: stub
//! `Duplicator` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/Duplicator.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class Duplicator : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         await PowerCmd.Apply<DuplicationPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Duplicator;

impl Hooks<PotionRef> for Duplicator {}

impl PotionBehavior for Duplicator {
    fn ported(&self) -> bool {
        false
    }
}
