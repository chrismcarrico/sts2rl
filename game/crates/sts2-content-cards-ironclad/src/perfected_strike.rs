// PORT-STATUS: stub
//! `PerfectedStrike` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PerfectedStrike.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PerfectedStrike : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Strike };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(6m),
//         new ExtraDamageVar(2m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.Owner.PlayerCombatState.AllCards.Count((CardModel c) => c.Tags.Contains(CardTag.Strike)))
//     });
//     public PerfectedStrike()
//         : base(2, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         AttackCommand attackCommand = DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx(null, null, "heavy_attack.mp3")
//             .WithHitVfxNode((Creature t) => NBigSlashVfx.Create(t))
//             .WithHitVfxNode((Creature t) => NBigSlashImpactVfx.Create(t));
//         if (DynamicVars.CalculatedDamage.Calculate(cardPlay.Target) > 12m)
//         {
//             attackCommand.WithAttackerAnim(Ironclad.GetHeavyAnimIfApplicable(Owner.Character), Ironclad.GetHeavyAttackDelayIfApplicable(Owner.Character));
//         }
//         await attackCommand.Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.ExtraDamage.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PerfectedStrike;

impl Hooks<CardUid> for PerfectedStrike {}

impl CardBehavior for PerfectedStrike {
    fn ported(&self) -> bool {
        false
    }
}
