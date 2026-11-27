// PORT-STATUS: done
//! `Unleash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Unleash.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Unleash : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.OstyAttack };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(6m),
//         new ExtraDamageVar(1m).FromOsty(),
//         new CalculatedDamageVar(ValueProp.Move).FromOsty().WithMultiplier((CardModel card, Creature? _) =>
//         {
//             Creature osty = card.Owner.Osty;
//             return (osty != null && osty.IsAlive) ? osty.CurrentHp : 0;
//         })
//     });
//     public Unleash()
//         : base(1, CardType.Attack, CardRarity.Basic, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromOsty(Owner.Osty, this).Targeting(cardPlay.Target)
//                 .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//                 .Execute(choiceContext);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Unleash;

impl Hooks<CardUid> for Unleash {}

impl CardBehavior for Unleash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        if cx.is_osty_alive_of(cx.owner(me)) {
            let osty = cx.osty_of(cx.owner(me)).expect("Owner.Osty");
            DamageCmd::attack_calculated(me, Var::CalculatedDamage).from_osty(osty, me).targeting(cx.g, target).execute(cx)?;
        }
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        match g.osty_of(g.owner(_me)) {
            Some(osty) if g.is_alive(osty) => Dec::from_i32(g.creature(osty).hp),
            _ => Dec::ZERO,
        }
    }
}
