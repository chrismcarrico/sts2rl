// PORT-STATUS: done
//! `Whetstone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Whetstone.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Whetstone : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override Task AfterObtained()
//     {
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c != null && c.Type == CardType.Attack && c.IsUpgradable).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Whetstone;

impl Hooks<RelicRef> for Whetstone {}

impl RelicBehavior for Whetstone {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `PileType.Deck.GetPile(Owner)`
        let mut list: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).ty() == CardType::Attack && cx.card(*c).is_upgradable()).collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Niche);
        list.truncate(cx.relic_var(RelicId::Whetstone, Var::Cards).trunc_i32().max(0) as usize);
        for item in list {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
