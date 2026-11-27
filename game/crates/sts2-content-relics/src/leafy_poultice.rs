// PORT-STATUS: done
//! `LeafyPoultice` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LeafyPoultice.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LeafyPoultice : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(12m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform));
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.MaxHp.BaseValue, isFromCard: false);
//         List<CardModel> source = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.Rarity == CardRarity.Basic).ToList();
//         CardModel cardModel = source.FirstOrDefault((CardModel c) => c.Tags.Contains(CardTag.Strike));
//         CardModel cardModel2 = source.FirstOrDefault((CardModel c) => c.Tags.Contains(CardTag.Defend));
//         List<CardTransformation> list = new List<CardTransformation>();
//         if (cardModel != null)
//         {
//             list.Add(new CardTransformation(cardModel));
//         }
//         if (cardModel2 != null)
//         {
//             list.Add(new CardTransformation(cardModel2));
//         }
//         await CardCmd.Transform(list, Owner.PlayerRng.Transformations);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LeafyPoultice;

impl Hooks<RelicRef> for LeafyPoultice {}

impl RelicBehavior for LeafyPoultice {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let max_hp = cx.relic_var(RelicId::LeafyPoultice, Var::MaxHp);
        CreatureCmd::lose_max_hp(cx, cx.owner_creature(_me), max_hp, false)?;
        // MP: `Owner` is the relic holder, not the first player
        let source: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).rarity() == CardRarity::Basic).collect();
        let strike = source.iter().copied().find(|c| cx.card(*c).tags().contains(Tags::STRIKE));
        let defend = source.iter().copied().find(|c| cx.card(*c).tags().contains(Tags::DEFEND));
        let mut list = Vec::new();
        if let Some(c) = strike {
            assert!(card::is_transformable(cx.g, c), "Non-removable cards cannot be transformed!");
            list.push(c);
        }
        if let Some(c) = defend {
            assert!(card::is_transformable(cx.g, c), "Non-removable cards cannot be transformed!");
            list.push(c);
        }
        // `CardCmd.Transform(list, Owner.PlayerRng.Transformations)`: each replacement is rolled, in
        // order, from the original's own transformation options (which do not depend on the piles).
        let mut transformations = Vec::with_capacity(list.len());
        for original in list {
            let replacement = run::with_rng(cx.g, RngSel::Player(cx.owner(_me), PStream::Transformations), |g, r| CardFactory::create_random_card_for_transform(g, original, false, r));
            transformations.push((original, replacement));
        }
        CardCmd::transform_many(cx, &transformations)?;
        Ok(())
    }
}
