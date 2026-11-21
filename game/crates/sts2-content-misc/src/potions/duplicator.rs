// PORT-STATUS: done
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
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let owner = cx.owner_creature(_me);
        PowerCmd::apply(cx, PowerId::DuplicationPower, owner, Dec::ONE, Some(owner), None)?;
        Ok(())
    }
}
