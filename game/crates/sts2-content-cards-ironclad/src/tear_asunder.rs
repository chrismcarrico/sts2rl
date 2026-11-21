// PORT-STATUS: done
//! `TearAsunder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/TearAsunder.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class TearAsunder : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[5]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new RepeatVar(1),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) => 1 + CombatManager.Instance.History.Entries.OfType<DamageReceivedEntry>().Count((DamageReceivedEntry e) => e.Receiver == card.Owner.Creature && e.Result.UnblockedDamage > 0))
//     });
//     public TearAsunder()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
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

pub struct TearAsunder;

impl Hooks<CardUid> for TearAsunder {}

impl CardBehavior for TearAsunder {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hits = vars::calculate(cx.g, me, Var::CalculatedHits, play.target).trunc_i32();
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let player = g.owner_creature(_me);
        let n = g
            .history()
            .iter()
            .filter(|e| matches!(&e.kind, HistoryKind::DamageReceived { result, .. } if result.receiver == player && result.unblocked_damage > 0))
            .count();
        Dec::from_i32(1 + n as i32)
    }
}
