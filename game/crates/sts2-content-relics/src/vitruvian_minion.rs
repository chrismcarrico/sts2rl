// PORT-STATUS: done
//! `VitruvianMinion` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/VitruvianMinion.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, ModifyBlockMultiplicative
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class VitruvianMinion : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (!cardSource.Tags.Contains(CardTag.Minion))
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (!cardSource.Tags.Contains(CardTag.Minion))
//         {
//             return 1m;
//         }
//         return 2m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VitruvianMinion;

hooks! { impl Hooks<RelicRef> for VitruvianMinion {
    fn modify_damage_multiplicative(&self, g: &Game, me: RelicRef, _target: Option<CreatureId>, _amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        let Some(card_source) = card_source else { return Dec::ONE };
        // MP: `if (cardSource.Owner != Owner) return 1m;`
        if g.card(card_source).owner != g.owner(me) {
            return Dec::ONE;
        }
        if !g.card(card_source).tags().contains(Tags::MINION) {
            return Dec::ONE;
        }
        dec!(2)
    }
    fn modify_block_multiplicative(&self, g: &Game, me: RelicRef, _target: CreatureId, _block: Dec, _props: ValueProp, card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        let Some(card_source) = card_source else { return Dec::ONE };
        // MP: `if (cardSource.Owner != Owner) return 1m;`
        if g.card(card_source).owner != g.owner(me) {
            return Dec::ONE;
        }
        if !g.card(card_source).tags().contains(Tags::MINION) {
            return Dec::ONE;
        }
        dec!(2)
    }
}}

impl RelicBehavior for VitruvianMinion {}
