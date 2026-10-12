// PORT-STATUS: done
//! `SeaGlass` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SeaGlass.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public class SeaGlass : RelicModel
// {
//     private const string _characterKey = "Character";
//     private ModelId? _characterId;
//     public override LocString Title
//     {
//         get
//         {
//             if (Character == null)
//             {
//                 return new LocString("relics", Id.Entry + ".title");
//             }
//             return new LocString("relics", Id.Entry + "." + Character.Id.Entry + ".title");
//         }
//     }
//     [SavedProperty]
//     public ModelId? CharacterId
//     {
//         get
//         {
//             return _characterId;
//         }
//         set
//         {
//             AssertMutable();
//             _characterId = value;
//             ((StringVar)DynamicVars["Character"]).StringValue = Character.Title.GetFormattedText();
//         }
//     }
//     private CharacterModel? Character
//     {
//         get
//         {
//             if (!(CharacterId != null))
//             {
//                 return null;
//             }
//             return ModelDb.GetById<CharacterModel>(CharacterId);
//         }
//     }
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(15),
//         new StringVar("Character")
//     });
//     public override async Task AfterObtained()
//     {
//         if (CharacterId == null)
//         {
//             Log.Error("Sea Glass was obtained without a character ID assigned! This could be a bug, or the player could have used the console. Defaulting to Ironclad");
//             CharacterId = ModelDb.Character<Ironclad>().Id;
//         }
//         int cardCount = DynamicVars.Cards.IntValue / 3;
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Character.CardPool), (CardModel c) => c.Rarity == CardRarity.Common).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         CardCreationOptions options2 = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Character.CardPool), (CardModel c) => c.Rarity == CardRarity.Uncommon).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         CardCreationOptions options3 = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Character.CardPool), (CardModel c) => c.Rarity == CardRarity.Rare).WithFlags(CardCreationFlags.NoRarityModification | CardCreationFlags.NoCardPoolModifications);
//         List<CardCreationResult> first = CardFactory.CreateForReward(Owner, cardCount, options).ToList();
//         List<CardCreationResult> second = CardFactory.CreateForReward(Owner, cardCount, options2).ToList();
//         List<CardCreationResult> second2 = CardFactory.CreateForReward(Owner, cardCount, options3).ToList();
//         List<CardCreationResult> list = first.Concat(second).Concat(second2).ToList();
//         foreach (CardModel item in await CardSelectCmd.FromSimpleGridForRewards(prefs: new CardSelectorPrefs(RelicModel.L10NLookup(Id.Entry + ".selectionScreenPrompt"), 0, list.Count), context: new BlockingPlayerChoiceContext(), cards: list, player: Owner))
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(item, PileType.Deck));
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SeaGlass;

/// `CharacterId` (`[SavedProperty]`): `CharacterId as i32 + 1`, 0 = null. Whoever creates the relic
/// (Orobas) sets it before the relic is obtained.
pub const CHARACTER_ID: usize = 0;

// DROPPED: `Title`, the `Character` StringVar (text only).

/// `Character`
fn character(g: &Game, me: RelicRef) -> Option<CharacterId> {
    match g.relic(me).unwrap().state[CHARACTER_ID] {
        0 => None,
        v => Some(CharacterId::ALL[(v - 1) as usize]),
    }
}

impl Hooks<RelicRef> for SeaGlass {}

impl RelicBehavior for SeaGlass {
    /// The `Character` StringVar (`Character.Title`), empty until a character is assigned.
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        let character = inst.and_then(|r| match r.state[CHARACTER_ID] {
            0 => None,
            v => CharacterId::ALL.get((v - 1) as usize).copied(),
        });
        vec![("Character", character.map_or(sts2_core::view::TextVar::Empty, sts2_core::view::TextVar::Character))]
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        if character(cx.g, me).is_none() {
            // "Sea Glass was obtained without a character ID assigned! ... Defaulting to Ironclad"
            cx.relic_mut(me).unwrap().state[CHARACTER_ID] = CharacterId::Ironclad as i32 + 1;
        }
        let pool = character(cx.g, me).expect("character").def().card_pool.expect("character has a card pool");
        let card_count = (cx.relic_var(RelicId::SeaGlass, Var::Cards).trunc_i32() / 3).max(0) as usize;
        let flags = CardCreationFlags::NO_RARITY_MODIFICATION | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS;
        let options = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::Rarity(CardRarity::Common)).with_flags(flags);
        let options2 = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::Rarity(CardRarity::Uncommon)).with_flags(flags);
        let options3 = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::Rarity(CardRarity::Rare)).with_flags(flags);
        let mut list = rewards::create_for_reward(cx, card_count, &options)?;
        list.extend(rewards::create_for_reward(cx, card_count, &options2)?);
        list.extend(rewards::create_for_reward(cx, card_count, &options3)?);
        let prefs = Prefs::range(Prompt::Source, 0, list.len() as i32);
        for item in CardSelectCmd::from_simple_grid_for_rewards(cx, &list, prefs)? {
            CardPileCmd::add_to(cx, item, PileType::Deck)?;
        }
        Ok(())
    }
}
