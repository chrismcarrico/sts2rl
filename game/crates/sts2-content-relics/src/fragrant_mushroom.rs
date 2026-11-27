// PORT-STATUS: done
//! `FragrantMushroom` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FragrantMushroom.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FragrantMushroom : RelicModel
// {
//     public const int hpLoss = 15;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar(15m),
//         new CardsVar(2)
//     });
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c?.IsUpgradable ?? false).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item, CardPreviewStyle.MessyLayout);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FragrantMushroom;

impl Hooks<RelicRef> for FragrantMushroom {}

impl RelicBehavior for FragrantMushroom {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let hp_loss = cx.relic_var(RelicId::FragrantMushroom, Var::HpLoss);
        CreatureCmd::damage_one(cx, cx.owner_creature(_me), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
        // MP: `Owner` is the relic holder, not the first player
        let mut list: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Niche);
        let count = cx.relic_var(RelicId::FragrantMushroom, Var::Cards).trunc_i32() as usize;
        for item in list.into_iter().take(count) {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}
