// PORT-STATUS: stub
//! `BeatIntoShape` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BeatIntoShape.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BeatIntoShape : CardModel
// {
//     private const string _calculatedForgeKey = "CalculatedForge";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DamageVar(5m, ValueProp.Move),
//         new CalculationBaseVar(5m),
//         new CalculationExtraVar(5m),
//         new CalculatedVar("CalculatedForge").WithMultiplier((CardModel card, Creature? target) => CombatManager.Instance.History.Entries.OfType<DamageReceivedEntry>().Count((DamageReceivedEntry e) => e.Receiver == target && e.Dealer == card.Owner.Creature && e.Result.Props.IsPoweredAttack() && e.HappenedThisTurn(card.CombatState)))
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public BeatIntoShape()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         AttackCommand attackCommand = await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//         decimal amount = ((CalculatedVar)DynamicVars["CalculatedForge"]).Calculate(cardPlay.Target);
//         amount -= (decimal)attackCommand.Results.Count() * DynamicVars.CalculationExtra.BaseValue;
//         await ForgeCmd.Forge(amount, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars.CalculationBase.UpgradeValueBy(2m);
//         DynamicVars.CalculationExtra.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeatIntoShape;

impl Hooks<CardUid> for BeatIntoShape {}

impl CardBehavior for BeatIntoShape {
    fn ported(&self) -> bool {
        false
    }
}
