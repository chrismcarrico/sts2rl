// PORT-STATUS: done
//! `Refract` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Refract.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Refract : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<GlassOrb>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new RepeatVar(2),
//         new DamageVar(9m, ValueProp.Move)
//     });
//     public Refract()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .OnlyPlayAnimOnce()
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             await OrbCmd.Channel<GlassOrb>(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Refract;

impl Hooks<CardUid> for Refract {}

impl CardBehavior for Refract {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(2).from_card(me).targeting(cx.g, target).execute(cx)?;
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Repeat) {
            OrbCmd::channel(cx, cx.owner(me), OrbId::GlassOrb)?;
            i += 1;
        }
        Ok(())
    }
}
