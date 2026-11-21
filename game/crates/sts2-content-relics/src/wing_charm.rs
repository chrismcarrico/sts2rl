// PORT-STATUS: done
//! `WingCharm` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WingCharm.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WingCharm : RelicModel
// {
//     private const string _swiftAmountKey = "SwiftAmount";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("SwiftAmount", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromEnchantment<Swift>(DynamicVars["SwiftAmount"].IntValue);
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         Swift canonicalSwift = ModelDb.Enchantment<Swift>();
//         List<CardCreationResult> list = cardRewards.Where((CardCreationResult r) => canonicalSwift.CanEnchant(r.Card)).ToList();
//         if (list.Count == 0)
//         {
//             return false;
//         }
//         CardCreationResult cardCreationResult = Owner.RunState.Rng.Niche.NextItem(list);
//         if (cardCreationResult == null)
//         {
//             return false;
//         }
//         CardModel card = Owner.RunState.CloneCard(cardCreationResult.Card);
//         CardCmd.Enchant<Swift>(card, DynamicVars["SwiftAmount"].BaseValue);
//         cardCreationResult.ModifyCard(card, this);
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WingCharm;

hooks! { impl Hooks<RelicRef> for WingCharm {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, _options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        let canonical_swift = EnchantmentId::Swift;
        let list: Vec<usize> = (0..cards.len()).filter(|i| CardCmd::can_enchant(cx.g, canonical_swift, cards[*i])).collect();
        if list.is_empty() {
            return Ok(());
        }
        let Some(i) = cx.rng(Stream::Niche).next_item(&list) else { return Ok(()) };
        let card = run::clone_card(cx.g, cards[i]);
        let amount = cx.relic_var(RelicId::WingCharm, Var::SwiftAmount);
        CardCmd::enchant(cx.g, canonical_swift, card, amount);
        cards[i] = card;
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for WingCharm {}
