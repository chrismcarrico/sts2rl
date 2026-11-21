// PORT-STATUS: done
//! `HelixDrill` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HelixDrill.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HelixDrill : CardModel
// {
//     private const string _calculatedHitsKey = "CalculatedHits";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(3m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedHits").WithMultiplier((CardModel card, Creature? _) =>
//         {
//             if (card.Pile == null)
//             {
//                 return 0m;
//             }
//             int num = (from e in CombatManager.Instance.History.Entries.OfType<EnergySpentEntry>()
//                 where e.HappenedThisTurn(card.CombatState) && e.Actor.Player == card.Owner
//                 select e).Sum((EnergySpentEntry c) => c.Amount);
//             if (card.Pile.Type == PileType.Play)
//             {
//                 num -= card.EnergyCost.GetWithModifiers(CostModifiers.All);
//             }
//             return num;
//         })
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public HelixDrill()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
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
// MP-OK: history entries are filtered by the card owner's creature (`e.Actor.Player == card.Owner`).

pub struct HelixDrill;

impl Hooks<CardUid> for HelixDrill {}

impl CardBehavior for HelixDrill {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        let hits = vars::calculate_int(cx.g, me, Var::CalculatedHits, Some(target));
        DamageCmd::attack(cx.card(me).var(Var::Damage)).with_hit_count(hits).from_card(me).targeting(cx.g, target).execute(cx)?;
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        // card.Pile == null
        if g.card(me).pile == PileType::None {
            return Dec::ZERO;
        }
        let mut num: i32 = g
            .history()
            .iter()
            .filter_map(|e| match &e.kind {
                // e.Actor.Player == card.Owner
                HistoryKind::EnergySpent { amount } if e.happened_this_turn(g) && e.actor == Some(g.owner_creature(me)) => Some(*amount),
                _ => None,
            })
            .sum();
        if g.card(me).pile == PileType::Play {
            num -= card::cost(g, me);
        }
        Dec::from_i32(num)
    }
}
