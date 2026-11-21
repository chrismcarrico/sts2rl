// PORT-STATUS: done
//! `ArchaicTooth` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ArchaicTooth.cs`
//
// Other overrides: Rarity, AfterCloned, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ArchaicTooth : RelicModel
// {
//     private const string _starterCardKey = "StarterCard";
//     private const string _ancientCardKey = "AncientCard";
//     private SerializableCard? _serializableStarterCard;
//     private SerializableCard? _serializableAncientCard;
//     private List<IHoverTip> _extraHoverTips = new List<IHoverTip>();
//     private static Dictionary<ModelId, CardModel> TranscendenceUpgrades => new Dictionary<ModelId, CardModel>
//     {
//         {
//             ModelDb.Card<Bash>().Id,
//             ModelDb.Card<Break>()
//         },
//         {
//             ModelDb.Card<Neutralize>().Id,
//             ModelDb.Card<Suppress>()
//         },
//         {
//             ModelDb.Card<Unleash>().Id,
//             ModelDb.Card<Protector>()
//         },
//         {
//             ModelDb.Card<FallingStar>().Id,
//             ModelDb.Card<MeteorShower>()
//         },
//         {
//             ModelDb.Card<Dualcast>().Id,
//             ModelDb.Card<Quadcast>()
//         }
//     };
//     public static List<CardModel> TranscendenceCards => TranscendenceUpgrades.Values.ToList();
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     [SavedProperty]
//     public SerializableCard? StarterCard
//     {
//         get
//         {
//             return _serializableStarterCard;
//         }
//         private set
//         {
//             AssertMutable();
//             _serializableStarterCard = value;
//             UpdateHoverTips();
//         }
//     }
//     [SavedProperty]
//     public SerializableCard? AncientCard
//     {
//         get
//         {
//             return _serializableAncientCard;
//         }
//         private set
//         {
//             AssertMutable();
//             _serializableAncientCard = value;
//             UpdateHoverTips();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("StarterCard"),
//         new StringVar("AncientCard")
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => _extraHoverTips;
//     protected override void AfterCloned()
//     {
//         base.AfterCloned();
//         _extraHoverTips = new List<IHoverTip>();
//     }
//     public bool SetupForPlayer(Player player)
//     {
//         AssertMutable();
//         CardModel transcendenceStarterCard = GetTranscendenceStarterCard(player);
//         if (transcendenceStarterCard != null)
//         {
//             StarterCard = transcendenceStarterCard.ToSerializable();
//             AncientCard = GetTranscendenceTransformedCard(transcendenceStarterCard).ToSerializable();
//             UpdateHoverTips();
//             return true;
//         }
//         return false;
//     }
//     public void SetupForTests(SerializableCard starterCard, SerializableCard ancientCard)
//     {
//         AssertMutable();
//         StarterCard = starterCard;
//         AncientCard = ancientCard;
//         UpdateHoverTips();
//     }
//     private void UpdateHoverTips()
//     {
//         _extraHoverTips.Clear();
//         if (StarterCard != null)
//         {
//             CardModel cardModel = CardModel.FromSerializable(StarterCard);
//             _extraHoverTips.AddRange(cardModel.HoverTips);
//             _extraHoverTips.Add(HoverTipFactory.FromCard(cardModel));
//             ((StringVar)DynamicVars["StarterCard"]).StringValue = cardModel.Title;
//         }
//         if (AncientCard != null)
//         {
//             CardModel cardModel2 = CardModel.FromSerializable(AncientCard);
//             _extraHoverTips.AddRange(cardModel2.HoverTips);
//             _extraHoverTips.Add(HoverTipFactory.FromCard(cardModel2));
//             ((StringVar)DynamicVars["AncientCard"]).StringValue = cardModel2.Title;
//         }
//     }
//     private CardModel? GetTranscendenceStarterCard(Player player)
//     {
//         return player.Deck.Cards.FirstOrDefault((CardModel c) => TranscendenceUpgrades.ContainsKey(c.Id));
//     }
//     private CardModel GetTranscendenceTransformedCard(CardModel starterCard)
//     {
//         if (TranscendenceUpgrades.TryGetValue(starterCard.Id, out CardModel value))
//         {
//             CardModel cardModel = starterCard.Owner.RunState.CreateCard(value, starterCard.Owner);
//             if (starterCard.IsUpgraded)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//             if (starterCard.Enchantment != null)
//             {
//                 EnchantmentModel enchantmentModel = (EnchantmentModel)starterCard.Enchantment.MutableClone();
//                 CardCmd.Enchant(enchantmentModel, cardModel, enchantmentModel.Amount);
//             }
//             return cardModel;
//         }
//         return Owner.RunState.CreateCard<Doubt>(starterCard.Owner);
//     }
//     public override async Task AfterObtained()
//     {
//         CardModel transcendenceStarterCard = GetTranscendenceStarterCard(Owner);
//         await CardCmd.Transform(transcendenceStarterCard, GetTranscendenceTransformedCard(transcendenceStarterCard));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_a::enchant_with_clone_of;
use sts2_core::shared::relics::TRANSCENDENCE_UPGRADES;

pub struct ArchaicTooth;

// DROPPED: StarterCard / AncientCard / SetupForPlayer / SetupForTests: they only feed the description's
// StringVars; AfterObtained recomputes both cards from the deck. (`SetupForPlayer`'s bool result is the
// Orobas event's offer condition: "the deck has a card in TRANSCENDENCE_UPGRADES".)

/// `GetTranscendenceTransformedCard(starterCard)`
fn transcendence_transformed_card(g: &mut Game, starter: CardUid) -> CardUid {
    let sid = g.card(starter).id;
    if let Some((_, value)) = TRANSCENDENCE_UPGRADES.iter().find(|(s, _)| *s == sid) {
        // MP: `Owner.RunState.CreateCard(..., Owner)`: the starter card's holder is the relic's owner.
        let card = run::create_card(g, g.card(starter).owner, *value);
        if g.card(starter).is_upgraded() {
            CardCmd::upgrade(g, card);
        }
        if g.card(starter).enchant.is_some() {
            enchant_with_clone_of(g, starter, card);
        }
        return card;
    }
    run::create_card(g, g.card(starter).owner, CardId::Doubt)
}

impl Hooks<RelicRef> for ArchaicTooth {}

impl RelicBehavior for ArchaicTooth {
    /// The `StarterCard` / `AncientCard` StringVars. The C# saves both cards on the relic
    /// (`SetupForPlayer`); here they are derived: before pickup from the deck's transcendence starter
    /// card, afterwards from the ancient card it became (empty once that card has left the deck).
    fn text_vars(&self, g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        // MP-APPROX: the relic's owner once held; before pickup (an offer) the first player's deck,
        // as `text_vars` does not receive the player the offer is for.
        let owner = inst.map_or(PlayerId::P0, |i| i.uid.owner());
        let in_deck = |pick: fn(&(CardId, CardId)) -> CardId| {
            g.player(owner).deck.iter().find_map(|c| TRANSCENDENCE_UPGRADES.iter().find(|p| pick(p) == g.card(*c).id).copied())
        };
        let pair = if inst.is_some() { in_deck(|p| p.1) } else { in_deck(|p| p.0) };
        match pair {
            Some((starter, ancient)) => vec![("StarterCard", sts2_core::view::TextVar::Card(starter)), ("AncientCard", sts2_core::view::TextVar::Card(ancient))],
            None => vec![("StarterCard", sts2_core::view::TextVar::Empty), ("AncientCard", sts2_core::view::TextVar::Empty)],
        }
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let starter = shared::relics::archaic_tooth::transcendence_starter_card(cx.g, cx.owner(_me)).expect("GetTranscendenceStarterCard(Owner)");
        let replacement = transcendence_transformed_card(cx.g, starter);
        CardCmd::transform(cx, starter, replacement)?;
        Ok(())
    }
}
