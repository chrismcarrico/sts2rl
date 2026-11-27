// PORT-STATUS: done
//! `LargeCapsule` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LargeCapsule.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LargeCapsule : RelicModel
// {
//     private const string _relicKey = "Relics";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new IntVar("Relics", 2m));
//     public override async Task AfterObtained()
//     {
//         for (int i = 0; i < DynamicVars["Relics"].IntValue; i++)
//         {
//             RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//             await RelicCmd.Obtain(relic, Owner);
//         }
//         List<CardPileAddResult> list = new List<CardPileAddResult>(2);
//         List<CardPileAddResult> list2 = list;
//         list2.Add(await CardPileCmd.Add(Owner.RunState.CreateCard(GetStrikeForCharacter(Owner.Character), Owner), PileType.Deck));
//         List<CardPileAddResult> list3 = list;
//         list3.Add(await CardPileCmd.Add(Owner.RunState.CreateCard(GetDefendForCharacter(Owner.Character), Owner), PileType.Deck));
//         CardCmd.PreviewCardPileAdd(list, 2f);
//     }
//     private static CardModel GetStrikeForCharacter(CharacterModel character)
//     {
//         if (TestMode.IsOn && character is Deprived)
//         {
//             return ModelDb.Card<StrikeIronclad>();
//         }
//         return character.CardPool.AllCards.First((CardModel c) => c.Rarity == CardRarity.Basic && c.Tags.Contains(CardTag.Strike));
//     }
//     private static CardModel GetDefendForCharacter(CharacterModel character)
//     {
//         if (TestMode.IsOn && character is Deprived)
//         {
//             return ModelDb.Card<DefendIronclad>();
//         }
//         return character.CardPool.AllCards.First((CardModel c) => c.Rarity == CardRarity.Basic && c.Tags.Contains(CardTag.Defend));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LargeCapsule;

/// `GetStrikeForCharacter` / `GetDefendForCharacter` (TestMode.IsOff branch).
fn basic_with_tag(character: CharacterId, tag: Tags) -> CardId {
    let pool = character.def().card_pool.expect("Character.CardPool");
    card_pools_members(pool).iter().copied().find(|c| c.def().rarity == CardRarity::Basic && c.def().tags.contains(tag)).expect("a basic card with that tag")
}

impl Hooks<RelicRef> for LargeCapsule {}

impl RelicBehavior for LargeCapsule {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        for _ in 0..cx.relic_var(RelicId::LargeCapsule, Var::Relics).trunc_i32() {
            let relic = relic_bag::pull_next_relic_from_front(cx.g, cx.owner(_me));
            RelicCmd::obtain(cx, cx.owner(_me), relic)?;
        }
        // MP: `Owner` is the relic holder, not the first player
        let character = cx.player(cx.owner(_me)).character;
        let strike = run::create_card(cx.g, cx.owner(_me), basic_with_tag(character, Tags::STRIKE));
        CardPileCmd::add_to(cx, strike, PileType::Deck)?;
        let defend = run::create_card(cx.g, cx.owner(_me), basic_with_tag(character, Tags::DEFEND));
        CardPileCmd::add_to(cx, defend, PileType::Deck)?;
        Ok(())
    }
}
