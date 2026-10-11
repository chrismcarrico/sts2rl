// PORT-STATUS: done
//! `Misery` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Misery.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Misery : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public Misery()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         List<PowerModel> originalDebuffs = (from p in cardPlay.Target.Powers
//             where p.TypeForCurrentAmount == PowerType.Debuff
//             select (PowerModel)p.ClonePreservingMutability()).ToList();
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         foreach (Creature enemy in CombatState.HittableEnemies)
//         {
//             if (enemy == cardPlay.Target)
//             {
//                 continue;
//             }
//             foreach (PowerModel item in originalDebuffs)
//             {
//                 PowerModel powerModel = PowerCmd.FindExistingInstanceForStacking(item, enemy, item.Applier);
//                 if (powerModel != null)
//                 {
//                     DoHackyThingsForSpecificPowers(powerModel);
//                     await PowerCmd.ModifyAmount(choiceContext, powerModel, item.Amount, item.Applier, this);
//                 }
//                 else
//                 {
//                     PowerModel power = (PowerModel)item.ClonePreservingMutability();
//                     DoHackyThingsForSpecificPowers(power);
//                     await PowerCmd.Apply(choiceContext, power, enemy, item.Amount, item.Applier, this);
//                 }
//             }
//         }
//     }
//     private static void DoHackyThingsForSpecificPowers(PowerModel power)
//     {
//         if (power is ITemporaryPower temporaryPower)
//         {
//             temporaryPower.IgnoreNextInstance();
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Misery;

impl Hooks<CardUid> for Misery {}

/// `PowerModel.GetTypeForAmount(amount)`
fn type_for_amount(g: &Game, p: PowerRef, amount: i32) -> PowerType {
    let def = g.power(p).id.def();
    let ty = power_b(def.id).power_type(g, p);
    if def.stack == PowerStackType::Counter && def.allow_negative && amount < 0 {
        return PowerType::Debuff;
    }
    if !def.allow_negative && ty == PowerType::Debuff && amount < 0 {
        return PowerType::Buff;
    }
    ty
}

/// `DoHackyThingsForSpecificPowers`: `ITemporaryPower.IgnoreNextInstance()`.
fn do_hacky_things_for_specific_powers(g: &mut Game, p: PowerRef) {
    if g.power(p).id.def().base != PowerBase::None {
        shared::temporary::ignore_next_instance(g, p);
    }
}

impl CardBehavior for Misery {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        // `ClonePreservingMutability()` snapshots of the target's debuffs, taken before the attack.
        let original_debuffs: Vec<PowerInst> = cx
            .powers_of(target)
            .filter(|&p| type_for_amount(cx.g, p, cx.power(p).amount) == PowerType::Debuff)
            .map(|p| cx.power(p).clone())
            .collect();
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        for enemy in cx.hittable_enemies() {
            if enemy == target {
                continue;
            }
            for item in &original_debuffs {
                let amount = Dec::from_i32(item.amount);
                match PowerCmd::find_existing_instance_for_stacking(cx.g, item.id, enemy, item.applier) {
                    Some(existing) => {
                        do_hacky_things_for_specific_powers(cx.g, existing);
                        PowerCmd::modify_amount(cx, existing, amount, item.applier, Some(me))?;
                    }
                    None => {
                        // A second `ClonePreservingMutability()`: memberwise copy with fresh internal data and no owner.
                        let power = PowerCmd::new_instance(cx.g, item.id, enemy);
                        {
                            let p = cx.power_mut(power);
                            p.applier = item.applier;
                            p.target = item.target;
                            p.skip_next_duration_tick = item.skip_next_duration_tick;
                            p.amount_on_turn_start = item.amount_on_turn_start;
                        }
                        do_hacky_things_for_specific_powers(cx.g, power);
                        PowerCmd::apply_instance(cx, power, enemy, amount, item.applier, Some(me))?;
                    }
                }
            }
        }
        Ok(())
    }
}
