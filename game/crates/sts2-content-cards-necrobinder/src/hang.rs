// PORT-STATUS: done
//! `Hang` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Hang.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Hang : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public Hang()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int powerAmount = cardPlay.Target.GetPowerAmount<HangPower>();
//         int num = Math.Max(2, powerAmount);
//         if (powerAmount + num > 999999999)
//         {
//             num = Math.Max(0, 999999999 - powerAmount);
//         }
//         await PowerCmd.Apply<HangPower>(choiceContext, cardPlay.Target, num, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hang;

impl Hooks<CardUid> for Hang {}

impl CardBehavior for Hang {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let power_amount = cx.power_amount(target, PowerId::HangPower);
        let mut num = 2.max(power_amount);
        // `powerAmount + num > 999999999` (checked in i64: the C# int sum cannot overflow at these magnitudes either).
        if power_amount as i64 + num as i64 > 999_999_999 {
            num = 0.max(999_999_999 - power_amount);
        }
        PowerCmd::apply(cx, PowerId::HangPower, target, Dec::from_i32(num), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
