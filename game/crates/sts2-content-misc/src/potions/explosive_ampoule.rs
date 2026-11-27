// PORT-STATUS: done
//! `ExplosiveAmpoule` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/ExplosiveAmpoule.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class ExplosiveAmpoule : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Common;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AllEnemies;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Unpowered));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         Creature player = Owner.Creature;
//         DamageVar damage = DynamicVars.Damage;
//         IReadOnlyList<Creature> targets = player.CombatState.HittableEnemies;
//         foreach (Creature item in targets)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NFireSmokePuffVfx.Create(item));
//         }
//         await Cmd.CustomScaledWait(0.2f, 0.3f);
//         await CreatureCmd.Damage(choiceContext, targets, damage.BaseValue, damage.Props, player, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct ExplosiveAmpoule;

impl Hooks<PotionRef> for ExplosiveAmpoule {}

impl PotionBehavior for ExplosiveAmpoule {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let player = cx.owner_creature(_me);
        let (damage, props) = potion_var_with_props(PotionId::ExplosiveAmpoule, Var::Damage);
        let targets = cx.hittable_enemies();
        CreatureCmd::damage(cx, &targets, damage, props, Some(player), None)?;
        Ok(())
    }
}
