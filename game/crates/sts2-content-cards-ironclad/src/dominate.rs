// PORT-STATUS: done
//! `Dominate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Dominate.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Dominate : CardModel
// {
//     private const string _strengthPerVulnerableKey = "StrengthPerVulnerable";
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<VulnerablePower>(1m),
//         new DynamicVar("StrengthPerVulnerable", 1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     public Dominate()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, DynamicVars["VulnerablePower"].BaseValue, Owner.Creature, this);
//         int num = cardPlay.Target.GetPower<VulnerablePower>()?.Amount ?? 0;
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, num, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["VulnerablePower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Dominate;

impl Hooks<CardUid> for Dominate {}

impl CardBehavior for Dominate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        PowerCmd::apply(cx, PowerId::VulnerablePower, target, cx.card(me).var(Var::VulnerablePower), Some(cx.owner_creature(me)), Some(me))?;
        let num = cx.get_power(target, PowerId::VulnerablePower).map_or(0, |p| cx.power(p).amount);
        PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), Dec::from_i32(num), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
