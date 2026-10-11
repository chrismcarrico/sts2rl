// PORT-STATUS: stub
//! `BurningSticks` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BurningSticks.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCardExhausted, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BurningSticks : RelicModel
// {
//     private bool _wasUsedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     private bool WasUsedThisCombat
//     {
//         get
//         {
//             return _wasUsedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _wasUsedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         WasUsedThisCombat = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner == Owner && !WasUsedThisCombat && card.Type == CardType.Skill)
//         {
//             Flash();
//             CardModel card2 = card.CreateClone();
//             await CardPileCmd.AddGeneratedCardToCombat(card2, PileType.Hand, Owner);
//             Status = RelicStatus.Normal;
//             WasUsedThisCombat = true;
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         WasUsedThisCombat = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BurningSticks;

impl Hooks<RelicRef> for BurningSticks {}

impl RelicBehavior for BurningSticks {
    fn ported(&self) -> bool {
        false
    }
}
