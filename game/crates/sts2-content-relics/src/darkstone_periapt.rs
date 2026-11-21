// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for DarkstonePeriapt {
    fn after_card_changed_piles(&self, cx: &mut Cx, _me: RelicRef, card: CardUid, _old_pile: PileType, _cloned_by: Option<ModelRef>) -> R {
        // MP: `card.Owner == Owner`
        if cx.card(card).pile == PileType::Deck && cx.card(card).owner == cx.owner(_me) && cx.card(card).ty() == CardType::Curse {
            let max_hp = cx.relic_var(RelicId::DarkstonePeriapt, Var::MaxHp);
            CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), max_hp)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for DarkstonePeriapt {}
