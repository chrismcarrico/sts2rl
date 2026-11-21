// PORT-STATUS: done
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

use crate::helpers_misc::*;

pub struct Inky;

impl Hooks<CardUid> for Inky {}

impl EnchantmentBehavior for Inky {
    fn on_play(&self, cx: &mut Cx, card: CardUid, play: &CardPlay) -> R {
        let targets: Vec<CreatureId> = if card::target_type(cx.g, card) != TargetType::AllEnemies {
            match play.target {
                Some(t) => vec![t],
                None => {
                    // C# builds a one-element list holding a null creature; `PowerCmd.Apply` returns before
                    // touching it only when combat is ending, and throws otherwise.
                    if hook::is_ending(cx.g) {
                        return Ok(());
                    }
                    panic!("Inky: cardPlay.Target is null for a card that does not target all enemies");
                }
            }
        } else {
            cx.hittable_enemies()
        };
        let weak = enchantment_var(EnchantmentId::Inky, Var::WeakPower);
        PowerCmd::apply_all(cx, PowerId::WeakPower, &targets, weak, Some(cx.owner_creature(card)), Some(card))?;
        Ok(())
    }

    fn enchant_damage_additive(&self, _g: &Game, _card: CardUid, _original: Dec, props: ValueProp) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ZERO;
        }
        enchantment_var(EnchantmentId::Inky, Var::Damage)
    }
}
