// PORT-STATUS: stub
//! `Debt` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Debt.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Debt : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(10));
//     public override bool HasTurnEndInHandEffect => true;
//     public Debt()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         int num = Mathf.Min(DynamicVars.Gold.IntValue, Owner.Gold);
//         await PlayerCmd.LoseGold(num, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Debt;

impl Hooks<CardUid> for Debt {}

impl CardBehavior for Debt {
    fn ported(&self) -> bool {
        false
    }
}
