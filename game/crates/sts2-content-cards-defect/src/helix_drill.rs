// PORT-STATUS: stub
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

pub struct HelixDrill;

impl Hooks<CardUid> for HelixDrill {}

impl CardBehavior for HelixDrill {
    fn ported(&self) -> bool {
        false
    }
}
