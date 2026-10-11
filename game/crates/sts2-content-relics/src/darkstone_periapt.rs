// PORT-STATUS: stub
//! `DarkstonePeriapt` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DarkstonePeriapt.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DarkstonePeriapt : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(6m));
//     public override async Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         CardPile? pile = card.Pile;
//         if (pile != null && pile.Type == PileType.Deck && card.Owner == Owner && card.Type == CardType.Curse)
//         {
//             Flash();
//             await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DarkstonePeriapt;

impl Hooks<RelicRef> for DarkstonePeriapt {}

impl RelicBehavior for DarkstonePeriapt {
    fn ported(&self) -> bool {
        false
    }
}
