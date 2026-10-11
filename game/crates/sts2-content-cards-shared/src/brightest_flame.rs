// PORT-STATUS: stub
//! `BrightestFlame` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BrightestFlame.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BrightestFlame : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new MaxHpVar(1m),
//         new EnergyVar(2),
//         new CardsVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public BrightestFlame()
//         : base(0, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//         await CreatureCmd.LoseMaxHp(choiceContext, Owner.Creature, DynamicVars.MaxHp.BaseValue, isFromCard: true);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BrightestFlame;

impl Hooks<CardUid> for BrightestFlame {}

impl CardBehavior for BrightestFlame {
    fn ported(&self) -> bool {
        false
    }
}
