// PORT-STATUS: done
//! `Regalite` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Regalite.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Regalite : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(2m, ValueProp.Unpowered));
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null, fast: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Regalite;

hooks! { impl Hooks<RelicRef> for Regalite {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, _me: RelicRef, _card: CardUid, creator: Option<PlayerId>) -> R {
        // MP: `if (creator != null && creator == Owner)`
        if creator == Some(cx.owner(_me)) {
            // `CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null, fast: true)`: the var's props are Unpowered.
            let block = cx.relic_var(RelicId::Regalite, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Regalite {}
