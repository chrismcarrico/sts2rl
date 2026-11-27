// PORT-STATUS: done
//! `PerfectFit` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/PerfectFit.cs`
//
// Hooks overridden in C#: ModifyShuffleOrder
// Other overrides: HasExtraCardText
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class PerfectFit : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override void ModifyShuffleOrder(Player player, List<CardModel> cards, bool isInitialShuffle)
//     {
//         if (!isInitialShuffle && cards.Contains(Card))
//         {
//             cards.Remove(Card);
//             cards.Insert(0, Card);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PerfectFit;

hooks! { impl Hooks<CardUid> for PerfectFit {
    fn modify_shuffle_order(&self, cx: &mut Cx, me: CardUid, player: PlayerId, is_initial_shuffle: bool) -> R {
        // `cards` is the list being shuffled: the engine exposes it as `Combat::shuffle_scratch` while
        // the hook runs for a non-initial shuffle (`CardPileCmd::shuffle`).
        if !is_initial_shuffle {
            // MP: `cards` is the shuffling player's list.
            let cards = &mut cx.pc_mut(player).shuffle_scratch;
            if let Some(i) = cards.iter().position(|c| *c == me) {
                cards.remove(i);
                cards.insert(0, me);
            }
        }
        Ok(())
    }
}}

impl EnchantmentBehavior for PerfectFit {}
