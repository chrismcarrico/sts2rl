// PORT-STATUS: done
//! `Astrolabe` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Astrolabe.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Astrolabe : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             CardModel cardModel = CardFactory.CreateRandomCardForTransform(item, isInCombat: false, Owner.RunState.Rng.Niche);
//             CardCmd.Upgrade(cardModel);
//             await CardCmd.Transform(item, cardModel);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Astrolabe;

impl Hooks<RelicRef> for Astrolabe {}

impl RelicBehavior for Astrolabe {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let count = cx.relic_var(RelicId::Astrolabe, Var::Cards).trunc_i32();
        let list = CardSelectCmd::from_deck_for_transformation(cx, cx.owner(_me), Prefs::transform(count))?;
        for item in list {
            let card = run::with_rng(cx.g, RngSel::Run(Stream::Niche), |g, r| CardFactory::create_random_card_for_transform(g, item, false, r));
            CardCmd::upgrade(cx.g, card);
            CardCmd::transform(cx, item, card)?;
        }
        Ok(())
    }
}
