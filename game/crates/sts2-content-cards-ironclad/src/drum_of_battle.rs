// PORT-STATUS: stub
//! `DrumOfBattle` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/DrumOfBattle.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class DrumOfBattle : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new EnergyVar(2)
//     });
//     public DrumOfBattle()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card == this && CombatState != null)
//         {
//             int playCount = await GeneratePlayCount(CombatState, null);
//             for (int i = 0; i < playCount; i++)
//             {
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DrumOfBattle;

impl Hooks<CardUid> for DrumOfBattle {}

impl CardBehavior for DrumOfBattle {
    fn ported(&self) -> bool {
        false
    }
}
