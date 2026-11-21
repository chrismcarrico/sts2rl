// PORT-STATUS: done
//! `Claws` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Claws.cs`
//
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Claws : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(6));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Maul>();
//     public override async Task AfterObtained()
//     {
//         CardSelectorPrefs prefs = new CardSelectorPrefs(SelectionScreenPrompt, 0, DynamicVars.Cards.IntValue)
//         {
//             Cancelable = false,
//             RequireManualConfirmation = true
//         };
//         List<CardTransformation> transformations = (await CardSelectCmd.FromDeckForTransformation(Owner, prefs, (CardModel c) => new CardTransformation(c, CreateMaulFromOriginal(c, forPreview: true)))).Select((CardModel original) => new CardTransformation(original, CreateMaulFromOriginal(original, forPreview: false))).ToList();
//         await CardCmd.Transform(transformations, Owner.PlayerRng.Transformations);
//     }
//     private CardModel CreateMaulFromOriginal(CardModel original, bool forPreview)
//     {
//         CardModel cardModel = (forPreview ? ModelDb.Card<Maul>().ToMutable() : Owner.RunState.CreateCard<Maul>(Owner));
//         if (original.IsUpgraded && cardModel.IsUpgradable)
//         {
//             if (forPreview)
//             {
//                 cardModel.UpgradeInternal();
//             }
//             else
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//         }
//         if (original.Enchantment != null)
//         {
//             EnchantmentModel enchantmentModel = (EnchantmentModel)original.Enchantment.MutableClone();
//             if (enchantmentModel.CanEnchant(cardModel))
//             {
//                 if (forPreview)
//                 {
//                     cardModel.EnchantInternal(enchantmentModel, enchantmentModel.Amount);
//                     enchantmentModel.ModifyCard();
//                 }
//                 else
//                 {
//                     CardCmd.Enchant(enchantmentModel, cardModel, enchantmentModel.Amount);
//                 }
//             }
//         }
//         return cardModel;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_a::enchant_with_clone_of;

pub struct Claws;

/// `CreateMaulFromOriginal(original, forPreview: false)` (the preview variant only feeds the selection UI).
fn create_maul_from_original(g: &mut Game, original: CardUid) -> CardUid {
    // MP: `Owner.RunState.CreateCard<Maul>(Owner)`: the original's holder is the relic's owner.
    let card = run::create_card(g, g.card(original).owner, CardId::Maul);
    if g.card(original).is_upgraded() && g.card(card).is_upgradable() {
        CardCmd::upgrade(g, card);
    }
    if let Some(e) = g.card(original).enchant.clone() {
        if CardCmd::can_enchant(g, e.id, card) {
            enchant_with_clone_of(g, original, card);
        }
    }
    card
}

impl Hooks<RelicRef> for Claws {}

impl RelicBehavior for Claws {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let count = cx.relic_var(RelicId::Claws, Var::Cards).trunc_i32();
        // Cancelable = false, RequireManualConfirmation = true
        let prefs = Prefs::range(Prompt::Source, 0, count).with_manual_confirmation();
        let selected = CardSelectCmd::from_deck_for_transformation(cx, cx.owner(_me), prefs)?;
        let mut transformations = Vec::with_capacity(selected.len());
        for original in selected {
            transformations.push((original, create_maul_from_original(cx.g, original)));
        }
        // Every transformation has a fixed replacement, so `Owner.PlayerRng.Transformations` is not drawn from.
        CardCmd::transform_many(cx, &transformations)?;
        Ok(())
    }
}
