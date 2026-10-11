// PORT-STATUS: stub
//! `HelicalDart` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HelicalDart.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HelicalDart : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Shiv>().Concat(new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>()));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Card.Tags.Contains(CardTag.Shiv))
//         {
//             Flash();
//             await PowerCmd.Apply<HelicalDartPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.IntValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HelicalDart;

impl Hooks<RelicRef> for HelicalDart {}

impl RelicBehavior for HelicalDart {
    fn ported(&self) -> bool {
        false
    }
}
