// PORT-STATUS: stub
//! `Inky` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Inky.cs`
//
// Other overrides: HasExtraCardText, ShowAmount, OnPlay, EnchantDamageAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Inky : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override bool ShowAmount => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(1m, ValueProp.Move),
//         new PowerVar<WeakPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         IReadOnlyList<Creature> targets;
//         if (Card.TargetType != TargetType.AllEnemies)
//         {
//             IReadOnlyList<Creature> readOnlyList = new _003C_003Ez__ReadOnlySingleElementList<Creature>(cardPlay.Target);
//             targets = readOnlyList;
//         }
//         else
//         {
//             targets = Card.CombatState.HittableEnemies;
//         }
//         await PowerCmd.Apply<WeakPower>(choiceContext, targets, DynamicVars.Weak.BaseValue, Card.Owner.Creature, Card);
//     }
//     public override decimal EnchantDamageAdditive(decimal originalDamage, ValueProp props)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         return DynamicVars.Damage.BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Inky;

impl Hooks<CardUid> for Inky {}

impl EnchantmentBehavior for Inky {
    fn ported(&self) -> bool {
        false
    }
}
