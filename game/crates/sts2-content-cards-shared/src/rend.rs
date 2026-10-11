// PORT-STATUS: done
//! `Rend` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rend.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rend : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(15m),
//         new ExtraDamageVar(5m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? target) => target?.Powers.Count(ShouldCountPower) ?? 0)
//     });
//     public Rend()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.ExtraDamage.UpgradeValueBy(3m);
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
//     private static bool ShouldCountPower(PowerModel power)
//     {
//         if (power.TypeForCurrentAmount == PowerType.Debuff)
//         {
//             return !(power is ITemporaryPower);
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rend;

/// `ShouldCountPower(power)`: `TypeForCurrentAmount == Debuff && !(power is ITemporaryPower)`.
fn should_count_power(g: &Game, p: PowerRef) -> bool {
    let inst = g.power(p);
    let def = inst.id.def();
    // `PowerModel.GetTypeForAmount(Amount)`
    let ty = power_b(inst.id).power_type(g, p);
    let type_for_current_amount = if def.stack == PowerStackType::Counter && def.allow_negative && inst.amount < 0 {
        PowerType::Debuff
    } else if !def.allow_negative && ty == PowerType::Debuff && inst.amount < 0 {
        PowerType::Buff
    } else {
        ty
    };
    if type_for_current_amount == PowerType::Debuff {
        // `ITemporaryPower` is implemented by the three `Temporary*Power` families only.
        return def.base == PowerBase::None;
    }
    false
}

impl Hooks<CardUid> for Rend {}

impl CardBehavior for Rend {
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, target: Option<CreatureId>) -> Dec {
        Dec::from_i32(target.map_or(0, |t| g.powers_of(t).filter(|&p| should_count_power(g, p)).count() as i32))
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }
}
