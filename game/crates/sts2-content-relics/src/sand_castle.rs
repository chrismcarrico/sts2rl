// PORT-STATUS: done
//! `SandCastle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SandCastle.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SandCastle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(6));
//     public override Task AfterObtained()
//     {
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c?.IsUpgradable ?? false).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//             .Take(DynamicVars.Cards.IntValue);
//         NRun.Instance?.GlobalUi.GridCardPreviewContainer.ForceMaxColumnsUntilEmpty(3);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item, CardPreviewStyle.GridLayout);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SandCastle;

impl Hooks<RelicRef> for SandCastle {}

impl RelicBehavior for SandCastle {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        // MP: `Owner` is the relic holder, not the first player
        let mut list: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Niche);
        let n = cx.relic_var(RelicId::SandCastle, Var::Cards).trunc_i32().max(0) as usize;
        for item in list.into_iter().take(n) {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
