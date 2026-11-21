// PORT-STATUS: done
//! `ArcaneScroll` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ArcaneScroll.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ArcaneScroll : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override async Task AfterObtained()
//     {
//         CardCreationOptions options = new CardCreationOptions(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool), CardCreationSource.Other, CardRarityOddsType.Uniform, (CardModel c) => c.Rarity == CardRarity.Rare).WithFlags(CardCreationFlags.NoUpgradeRoll);
//         List<CardModel> list = (from r in CardFactory.CreateForReward(Owner, DynamicVars.Cards.IntValue, options)
//             select r.Card).ToList();
//         if (list.Count > 0)
//         {
//             CardModel card = list[0];
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck));
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ArcaneScroll;

impl Hooks<RelicRef> for ArcaneScroll {}

impl RelicBehavior for ArcaneScroll {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner` is the relic holder, not the first player
        let pool = cx.player(cx.owner(_me)).character.def().card_pool.expect("Character.CardPool");
        let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::Uniform, CardFilter::Rarity(CardRarity::Rare))
            .with_flags(CardCreationFlags::NO_UPGRADE_ROLL);
        let count = cx.relic_var(RelicId::ArcaneScroll, Var::Cards).trunc_i32();
        let list = rewards::create_for_reward(cx, cx.owner(_me), count as usize, &options)?;
        if !list.is_empty() {
            CardPileCmd::add_to(cx, list[0], PileType::Deck)?;
        }
        Ok(())
    }
}
