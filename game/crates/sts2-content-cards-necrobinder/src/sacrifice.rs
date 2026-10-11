// PORT-STATUS: stub
//! `Sacrifice` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Sacrifice.cs`
//
// Other overrides: ShouldGlowRedInternal, CanonicalKeywords, GainsBlock, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Sacrifice : CardModel
// {
//     protected override bool ShouldGlowRedInternal => Owner.IsOstyMissing;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     public override bool GainsBlock => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => card.Owner.IsOstyAlive ? (card.Owner.Osty.MaxHp * 2) : 0)
//     });
//     public Sacrifice()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (!Osty.CheckMissingWithAnim(Owner))
//         {
//             decimal blockGain = DynamicVars.CalculatedBlock.Calculate(cardPlay.Target);
//             await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//             await CreatureCmd.Kill(Owner.Osty);
//             await CreatureCmd.GainBlock(Owner.Creature, blockGain, DynamicVars.CalculatedBlock.Props, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Sacrifice;

impl Hooks<CardUid> for Sacrifice {}

impl CardBehavior for Sacrifice {
    fn ported(&self) -> bool {
        false
    }
}
