// PORT-STATUS: done
//! `PaelsTooth` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsTooth.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount, HasUponPickupEffect, AfterCloned, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsTooth : RelicModel
// {
//     public const int cardsCount = 5;
//     private const string _cardTitlesKey = "CardTitles";
//     private List<SerializableCard> _serializableCards = new List<SerializableCard>();
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter
//     {
//         get
//         {
//             if (IsMutable)
//             {
//                 return _serializableCards.Count > 0;
//             }
//             return false;
//         }
//     }
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsMutable)
//             {
//                 return 0;
//             }
//             return _serializableCards.Count;
//         }
//     }
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(5),
//         new StringVar("CardTitles")
//     });
//     [SavedProperty]
//     public List<SerializableCard> SerializableCards
//     {
//         get
//         {
//             return _serializableCards;
//         }
//         private set
//         {
//             AssertMutable();
//             _serializableCards.Clear();
//             _serializableCards.AddRange(value);
//             UpdateCardList();
//         }
//     }
//     protected override void AfterCloned()
//     {
//         base.AfterCloned();
//         _serializableCards = new List<SerializableCard>();
//     }
//     public override async Task AfterObtained()
//     {
//         IEnumerable<CardModel> enumerable = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner, filter: (CardModel c) => c.IsUpgradable)).OrderBy((CardModel c) => c.Id.Entry, StringComparer.Ordinal);
//         foreach (CardModel item in enumerable)
//         {
//             CardModel cardModel = (CardModel)item.MutableClone();
//             SerializableCards.Add(cardModel.ToSerializable());
//             await CardPileCmd.RemoveFromDeck(item);
//         }
//         UpdateCardList();
//     }
//     public override async Task AfterCombatEnd(CombatRoom room)
//     {
//         if (!Owner.Creature.IsDead && SerializableCards.Count != 0)
//         {
//             Flash();
//             await Cmd.CustomScaledWait(0.1f, 1f);
//             SerializableCard serializableCard = Owner.PlayerRng.Rewards.NextItem(SerializableCards);
//             CardModel cardModel = CardModel.FromSerializable(serializableCard);
//             if (!Owner.RunState.ContainsCard(cardModel))
//             {
//                 Owner.RunState.AddCard(cardModel, Owner);
//             }
//             if (cardModel.IsUpgradable)
//             {
//                 CardCmd.Upgrade(cardModel, CardPreviewStyle.MessyLayout);
//             }
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(cardModel, PileType.Deck));
//             Status = ((SerializableCards.Count <= 0) ? RelicStatus.Disabled : RelicStatus.Normal);
//             SerializableCards.Remove(serializableCard);
//             UpdateCardList();
//         }
//     }
//     private void UpdateCardList()
//     {
//         Status = ((SerializableCards.Count <= 0) ? RelicStatus.Disabled : RelicStatus.Normal);
//         StringVar stringVar = (StringVar)DynamicVars["CardTitles"];
//         if (SerializableCards.Count == 0)
//         {
//             stringVar.StringValue = string.Empty;
//         }
//         else
//         {
//             stringVar.StringValue = string.Join('\n', SerializableCards.Select((SerializableCard c) => "- " + SaveUtil.CardOrDeprecated(c.Id).Title));
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public void DebugAddCard(SerializableCard card)
//     {
//         SerializableCards.Add(card);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsTooth;

/// `SerializableCards` (`[SavedProperty]`, at most `cardsCount` = 5 entries): slots 0.. hold, in list order,
/// `uid + 1` of a pile-less run copy of each removed card (0 = no entry).
const MAX_CARDS: usize = 6;

fn stored(g: &Game, me: RelicRef) -> Vec<CardUid> {
    g.relic(me).unwrap().state.iter().take_while(|v| **v != 0).map(|v| CardUid((*v - 1) as u32)).collect()
}

fn store(g: &mut Game, me: RelicRef, cards: &[CardUid]) {
    assert!(cards.len() <= MAX_CARDS, "PaelsTooth can hold at most {MAX_CARDS} cards");
    let st = &mut g.relic_mut(me).unwrap().state;
    *st = [0; 6];
    for (i, c) in cards.iter().enumerate() {
        st[i] = c.0 as i32 + 1;
    }
}

hooks! { impl Hooks<RelicRef> for PaelsTooth {
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let mut cards = stored(cx.g, me);
        if !cx.is_dead(cx.player_creature()) && !cards.is_empty() {
            let serializable_card = cx.player_rng(PStream::Rewards).next_item(&cards).expect("non-empty");
            // `CardModel.FromSerializable(serializableCard)`: the stored copy itself.
            let card_model = serializable_card;
            if cx.card(card_model).is_upgradable() {
                CardCmd::upgrade(cx.g, card_model);
            }
            CardPileCmd::add_to(cx, card_model, PileType::Deck)?;
            if let Some(i) = cards.iter().position(|c| *c == serializable_card) {
                cards.remove(i);
            }
            store(cx.g, me, &cards);
        }
        Ok(())
    }
}}

impl RelicBehavior for PaelsTooth {
    /// The `CardTitles` StringVar: the titles of the cards still held.
    fn text_vars(&self, g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        let cards: Vec<CardUid> = inst
            .map(|r| r.state.iter().take_while(|v| **v != 0).map(|v| CardUid((*v - 1) as u32)).filter(|c| c.idx() < g.cards.len()).collect())
            .unwrap_or_default();
        vec![("CardTitles", if cards.is_empty() { sts2_core::view::TextVar::Empty } else { sts2_core::view::TextVar::Cards(cards) })]
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::PaelsTooth, Var::Cards).trunc_i32();
        let filter = |g: &Game, c: CardUid| g.card(c).is_upgradable();
        let mut enumerable = CardSelectCmd::from_deck_for_removal(cx, Prefs::remove(n), Some(&filter))?;
        // `.OrderBy(c => c.Id.Entry, StringComparer.Ordinal)` (stable).
        enumerable.sort_by(|a, b| cx.card(*a).id.slug().as_bytes().cmp(cx.card(*b).id.slug().as_bytes()));
        let mut cards = stored(cx.g, me);
        for item in enumerable {
            // `item.MutableClone().ToSerializable()`
            let card_model = run::clone_card(cx.g, item);
            cards.push(card_model);
            store(cx.g, me, &cards);
            CardPileCmd::remove_from_deck(cx, &[item])?;
        }
        Ok(())
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let n = stored(g, me).len() as i32;
        if n > 0 { Some(n) } else { None }
    }
}
