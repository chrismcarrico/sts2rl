// PORT-STATUS: done
//! `Putrefy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Putrefy.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Putrefy : CardModel
// {
//     private const string _powerKey = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 2m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<WeakPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     public Putrefy()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int amount = DynamicVars["Power"].IntValue;
//         await PowerCmd.Apply<WeakPower>(choiceContext, cardPlay.Target, amount, Owner.Creature, this);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, amount, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Power"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Putrefy;

impl Hooks<CardUid> for Putrefy {}

impl CardBehavior for Putrefy {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let amount = Dec::from_i32(cx.card(me).var_int(Var::Power));
        PowerCmd::apply(cx, PowerId::WeakPower, target, amount, Some(cx.owner_creature(me)), Some(me))?;
        PowerCmd::apply(cx, PowerId::VulnerablePower, target, amount, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
