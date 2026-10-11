// PORT-STATUS: stub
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

pub struct ExplosiveAmpoule;

impl Hooks<PotionRef> for ExplosiveAmpoule {}

impl PotionBehavior for ExplosiveAmpoule {
    fn ported(&self) -> bool {
        false
    }
}
