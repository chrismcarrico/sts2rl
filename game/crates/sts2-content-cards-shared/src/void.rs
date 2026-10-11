// PORT-STATUS: stub
//! `Void` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Void.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Void : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Unplayable,
//         CardKeyword.Ethereal
//     });
//     public Void()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card == this)
//         {
//             await Cmd.Wait(0.25f);
//             await PlayerCmd.LoseEnergy(DynamicVars.Energy.IntValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Void;

impl Hooks<CardUid> for Void {}

impl CardBehavior for Void {
    fn ported(&self) -> bool {
        false
    }
}
