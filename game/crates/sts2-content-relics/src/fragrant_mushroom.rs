// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
