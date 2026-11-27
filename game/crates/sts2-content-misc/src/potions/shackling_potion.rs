// PORT-STATUS: done
//! `ShacklingPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/ShacklingPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class ShacklingPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AllEnemies;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(7m));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         Creature creature = Owner.Creature;
//         foreach (Creature hittableEnemy in creature.CombatState.HittableEnemies)
//         {
//             NCombatRoom.Instance?.PlaySplashVfx(hittableEnemy, new Color("91a19f"));
//         }
//         await PowerCmd.Apply<ShacklingPotionPower>(choiceContext, creature.CombatState.HittableEnemies, DynamicVars.Strength.IntValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShacklingPotion;

impl Hooks<PotionRef> for ShacklingPotion {}

impl PotionBehavior for ShacklingPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let creature = cx.owner_creature(_me);
        let targets = cx.hittable_enemies();
        let amount = Dec::from_i32(cx.potion_var(PotionId::ShacklingPotion, Var::StrengthPower).trunc_i32());
        PowerCmd::apply_all(cx, PowerId::ShacklingPotionPower, &targets, amount, Some(creature), None)?;
        Ok(())
    }
}
