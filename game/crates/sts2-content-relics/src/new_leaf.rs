// PORT-STATUS: done
//! `NewLeaf` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NewLeaf.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NewLeaf : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Owner.RunState.Rng.Niche);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NewLeaf;

impl Hooks<RelicRef> for NewLeaf {}

impl RelicBehavior for NewLeaf {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let n = cx.relic_var(RelicId::NewLeaf, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_transformation(cx, Prefs::transform(n))?;
        for item in list {
            // `CardCmd.TransformToRandom(item, Rng.Niche)`: `CardTransformation(item).GetReplacement(rng)`
            // = `CardFactory.CreateRandomCardForTransform(item, isInCombat: false, rng)`, then `Transform`.
            let replacement = run::with_rng(cx.g, RngSel::Run(Stream::Niche), |g, rng| CardFactory::create_random_card_for_transform(g, item, false, rng));
            CardCmd::transform(cx, item, replacement)?;
        }
        Ok(())
    }
}
