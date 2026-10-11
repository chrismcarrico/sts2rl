// PORT-STATUS: stub
//! `HexPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HexPower.cs`
//
// Hooks overridden in C#: TryModifyKeywordsInCombat, AfterCardEnteredCombat, AfterDeath
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HexPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Hexed>(Amount);
//     public override bool TryModifyKeywordsInCombat(CardModel card, ISet<CardKeyword> keywords)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return false;
//         }
//         if (!(card.Affliction is Hexed))
//         {
//             return false;
//         }
//         return keywords.Add(CardKeyword.Ethereal);
//     }
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (CardModel allCard in Owner.Player.PlayerCombatState.AllCards)
//         {
//             await Afflict(allCard);
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player)
//         {
//             await Afflict(card);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         foreach (CardModel allCard in Owner.Player.PlayerCombatState.AllCards)
//         {
//             if (allCard.Affliction is Hexed)
//             {
//                 CardCmd.ClearAffliction(allCard);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     private async Task Afflict(CardModel card)
//     {
//         if (card.Affliction == null)
//         {
//             await CardCmd.Afflict<Hexed>(card, Amount);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HexPower;

impl Hooks<PowerRef> for HexPower {}

impl PowerBehavior for HexPower {
    fn ported(&self) -> bool {
        false
    }
}
