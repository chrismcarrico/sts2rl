// PORT-STATUS: done
//! `PotionOfBinding` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PotionOfBinding.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PotionOfBinding : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AllEnemies;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<VulnerablePower>(1m),
//         new PowerVar<WeakPower>(1m)
//     });
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<WeakPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         IReadOnlyList<Creature> targets = Owner.Creature.CombatState.HittableEnemies;
//         foreach (Creature item in targets)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NSmokePuffVfx.Create(item, NSmokePuffVfx.SmokePuffColor.Green));
//         }
//         await PowerCmd.Apply<WeakPower>(choiceContext, targets, DynamicVars["VulnerablePower"].IntValue, Owner.Creature, null);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, targets, DynamicVars["WeakPower"].IntValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PotionOfBinding;

impl Hooks<PotionRef> for PotionOfBinding {}

impl PotionBehavior for PotionOfBinding {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let owner = cx.owner_creature(_me);
        let targets = cx.hittable_enemies();
        // The C# reads the two vars crossed (Weak uses "VulnerablePower", Vulnerable uses "WeakPower"); kept.
        let weak = Dec::from_i32(cx.potion_var(PotionId::PotionOfBinding, Var::VulnerablePower).trunc_i32());
        PowerCmd::apply_all(cx, PowerId::WeakPower, &targets, weak, Some(owner), None)?;
        let vulnerable = Dec::from_i32(cx.potion_var(PotionId::PotionOfBinding, Var::WeakPower).trunc_i32());
        PowerCmd::apply_all(cx, PowerId::VulnerablePower, &targets, vulnerable, Some(owner), None)?;
        Ok(())
    }
}
