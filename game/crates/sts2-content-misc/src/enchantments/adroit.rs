// PORT-STATUS: done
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

use crate::helpers_misc::*;

pub struct Adroit;

impl Hooks<CardUid> for Adroit {}

impl EnchantmentBehavior for Adroit {
    fn on_play(&self, cx: &mut Cx, card: CardUid, play: &CardPlay) -> R {
        // `DynamicVars.Block`: a `BlockVar(0m, ValueProp.Move)` whose base value `RecalculateValues()` keeps
        // equal to `Amount`, so the amount is read directly.
        let amount = Dec::from_i32(enchantment(cx.g, card).amount);
        let props = EnchantmentId::Adroit.def().vars.iter().find(|v| v.key == Var::Block).expect("Block").props;
        CreatureCmd::gain_block(cx, cx.owner_creature(card), amount, props, Some(play))?;
        Ok(())
    }
    // `RecalculateValues`: `DynamicVars.Block.BaseValue = Amount`; folded into `on_play` (see above).
}
