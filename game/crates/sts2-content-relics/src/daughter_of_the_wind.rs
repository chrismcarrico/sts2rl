// PORT-STATUS: done
//! `DaughterOfTheWind` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DaughterOfTheWind.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DaughterOfTheWind : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(1m, ValueProp.Unpowered));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Type == CardType.Attack && cardPlay.Card.Owner == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DaughterOfTheWind;

hooks! { impl Hooks<RelicRef> for DaughterOfTheWind {
    fn after_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner`
        if cx.card(play.card).ty() == CardType::Attack && cx.card(play.card).owner == cx.owner(_me) {
            let block = cx.relic_var(RelicId::DaughterOfTheWind, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for DaughterOfTheWind {}
