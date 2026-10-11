// PORT-STATUS: stub
//! `Regret` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Regret.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Regret : CardModel
// {
//     private int _cardsInHand;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     private int CardsInHand
//     {
//         get
//         {
//             return _cardsInHand;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsInHand = value;
//         }
//     }
//     public override bool HasTurnEndInHandEffect => true;
//     public Regret()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Pile.Type != PileType.Hand)
//         {
//             return Task.CompletedTask;
//         }
//         CardsInHand = Pile.Cards.Count;
//         return Task.CompletedTask;
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, CardsInHand, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         CardsInHand = 0;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Regret;

impl Hooks<CardUid> for Regret {}

impl CardBehavior for Regret {
    fn ported(&self) -> bool {
        false
    }
}
