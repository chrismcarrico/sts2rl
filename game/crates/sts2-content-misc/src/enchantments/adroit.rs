// PORT-STATUS: stub
//! `Adroit` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Adroit.cs`
//
// Other overrides: HasExtraCardText, ShowAmount, OnPlay, RecalculateValues
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Adroit : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     public override bool ShowAmount => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(0m, ValueProp.Move));
//     public override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay? cardPlay)
//     {
//         await CreatureCmd.GainBlock(Card.Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     public override void RecalculateValues()
//     {
//         DynamicVars.Block.BaseValue = Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Adroit;

impl Hooks<CardUid> for Adroit {}

impl EnchantmentBehavior for Adroit {
    fn ported(&self) -> bool {
        false
    }
}
