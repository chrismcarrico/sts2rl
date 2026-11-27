// PORT-STATUS: done
//! `NoEscape` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/NoEscape.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class NoEscape : CardModel
// {
//     private const string _calculatedDoomKey = "CalculatedDoom";
//     private const string _doomThresholdKey = "DoomThreshold";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DynamicVar("DoomThreshold", 10m),
//         new CalculationBaseVar(10m),
//         new CalculationExtraVar(5m),
//         new CalculatedVar("CalculatedDoom").WithMultiplier((CardModel card, Creature? target) =>
//         {
//             int num = target?.GetPowerAmount<DoomPower>() ?? 0;
//             decimal baseValue = card.DynamicVars["DoomThreshold"].BaseValue;
//             return Math.Floor((decimal)num / baseValue);
//         })
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     public NoEscape()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<DoomPower>(choiceContext, cardPlay.Target, ((CalculatedVar)DynamicVars["CalculatedDoom"]).Calculate(cardPlay.Target), Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.CalculationBase.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NoEscape;

impl Hooks<CardUid> for NoEscape {}

impl CardBehavior for NoEscape {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let amount = vars::calculate(cx.g, me, Var::CalculatedDoom, Some(target));
        PowerCmd::apply(cx, PowerId::DoomPower, target, amount, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, target: Option<CreatureId>) -> Dec {
        let num = target.map_or(0, |t| g.power_amount(t, PowerId::DoomPower));
        let base_value = g.card(me).var(Var::DoomThreshold);
        (Dec::from_i32(num) / base_value).floor()
    }
}
