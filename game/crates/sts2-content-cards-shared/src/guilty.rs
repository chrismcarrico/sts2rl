// PORT-STATUS: done
//! `Guilty` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Guilty.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Guilty : CardModel
// {
//     public const int maxCombats = 5;
//     private const string _combatsKey = "Combats";
//     private int _combatsSeen;
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", 5m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             DynamicVars["Combats"].BaseValue = 5 - CombatsSeen;
//         }
//     }
//     public Guilty()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override async Task AfterCombatEnd(CombatRoom _)
//     {
//         CardPile? pile = Pile;
//         if (pile != null && pile.Type == PileType.Deck)
//         {
//             CombatsSeen++;
//             if (CombatsSeen >= 5 && Pile.Type == PileType.Deck)
//             {
//                 await CardPileCmd.RemoveFromDeck(this);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Guilty;

/// `maxCombats`
pub const MAX_COMBATS: i32 = 5;
/// `_combatsSeen` (`[SavedProperty] CombatsSeen`); the setter also writes `DynamicVars["Combats"]`.
pub const COMBATS_SEEN: usize = 0;

hooks! { impl Hooks<CardUid> for Guilty {
    fn after_combat_end(&self, cx: &mut Cx, me: CardUid, _room: &RoomInfo) -> R {
        if cx.card(me).pile == PileType::Deck {
            let seen = {
                let c = cx.card_mut(me);
                c.state[COMBATS_SEEN] += 1;
                let seen = c.state[COMBATS_SEEN];
                c.set_var(Var::Combats, Dec::from_i32(MAX_COMBATS - seen));
                seen
            };
            if seen >= MAX_COMBATS && cx.card(me).pile == PileType::Deck {
                CardPileCmd::remove_from_deck(cx, &[me])?;
            }
        }
        Ok(())
    }
}}

impl CardBehavior for Guilty {}
