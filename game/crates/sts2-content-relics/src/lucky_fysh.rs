// PORT-STATUS: done
//! `LuckyFysh` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LuckyFysh.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: Rarity, IsAllowedInShops, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LuckyFysh : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(15));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         CardPile? pile = card.Pile;
//         if (pile != null && pile.Type == PileType.Deck && card.Owner == Owner)
//         {
//             Flash();
//             await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LuckyFysh;

hooks! { impl Hooks<RelicRef> for LuckyFysh {
    fn after_card_changed_piles(&self, cx: &mut Cx, _me: RelicRef, card: CardUid, _old_pile: PileType, _cloned_by: Option<ModelRef>) -> R {
        // MP: `card.Owner == Owner`
        if cx.card(card).pile == PileType::Deck && cx.card(card).owner == cx.owner(_me) {
            let gold = cx.relic_var(RelicId::LuckyFysh, Var::Gold);
            PlayerCmd::gain_gold(cx, cx.owner(_me), gold)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for LuckyFysh {
    fn is_allowed(&self, g: &Game) -> bool {
        // `RelicModel.IsBeforeAct3TreasureChest(runState)`: `TotalFloor < 41` in single player.
        let total_floor = if g.in_run() { run::total_floor_of(g) } else { g.total_floor };
        total_floor < 41
    }
}
