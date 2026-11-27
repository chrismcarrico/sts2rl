// PORT-STATUS: done
//! `IceLance` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/IceLance.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class IceLance : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<FrostOrb>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(19m, ValueProp.Move),
//         new RepeatVar(3)
//     });
//     public IceLance()
//         : base(3, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             await OrbCmd.Channel<FrostOrb>(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IceLance;

impl Hooks<CardUid> for IceLance {}

impl CardBehavior for IceLance {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        let mut i = 0;
        while i < cx.card(me).var_int(Var::Repeat) {
            OrbCmd::channel(cx, cx.owner(me), OrbId::FrostOrb)?;
            i += 1;
        }
        Ok(())
    }
}
