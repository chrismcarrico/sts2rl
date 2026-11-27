// PORT-STATUS: done
//! `PoisonPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PoisonPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PoisonPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyEnemy;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(6m));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(target);
//         if (nCreature != null)
//         {
//             NGaseousImpactVfx child = NGaseousImpactVfx.Create(nCreature.VfxSpawnPosition, new Color("83eb85"));
//             NCombatRoom.Instance.CombatVfxContainer.AddChildSafely(child);
//         }
//         await PowerCmd.Apply<PoisonPower>(choiceContext, target, DynamicVars.Poison.BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PoisonPotion;

impl Hooks<PotionRef> for PoisonPotion {}

impl PotionBehavior for PoisonPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let amount = cx.potion_var(PotionId::PoisonPotion, Var::PoisonPower);
        PowerCmd::apply(cx, PowerId::PoisonPower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }

}
