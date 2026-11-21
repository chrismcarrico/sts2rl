// PORT-STATUS: done
//! `SetupStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SetupStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SetupStrike : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new PowerVar<StrengthPower>(2m)
//     });
//     public SetupStrike()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<SetupStrikePower>(choiceContext, Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars.Strength.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SetupStrike;

impl Hooks<CardUid> for SetupStrike {}

impl CardBehavior for SetupStrike {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
        PowerCmd::apply(cx, PowerId::SetupStrikePower, cx.owner_creature(me), cx.card(me).var(Var::StrengthPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
