// PORT-STATUS: done
//! `PullFromBelow` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PullFromBelow.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PullFromBelow : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) => CombatManager.Instance.History.Entries.OfType<CardPlayFinishedEntry>().Count((CardPlayFinishedEntry e) => e.CardPlay.Card.Owner == card.Owner && e.WasEthereal))
//     });
//     public PullFromBelow()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount((int)((CalculatedVar)DynamicVars["CalculatedHits"]).Calculate(cardPlay.Target)).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PullFromBelow;

impl Hooks<CardUid> for PullFromBelow {}

impl CardBehavior for PullFromBelow {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hits = vars::calculate_int(cx.g, me, Var::CalculatedHits, Some(target));
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        // MP: `e.CardPlay.Card.Owner == card.Owner && e.WasEthereal`
        let owner = g.owner(me);
        let n = g
            .history()
            .iter()
            .filter(|e| matches!(&e.kind, HistoryKind::CardPlayFinished { was_ethereal: true, play, .. } if g.card(play.card).owner == owner))
            .count();
        Dec::from_i32(n as i32)
    }
}
