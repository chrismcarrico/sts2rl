// PORT-STATUS: done
//! `TheAbacus` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TheAbacus.cs`
//
// Hooks overridden in C#: AfterShuffle
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TheAbacus : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(6m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterShuffle(PlayerChoiceContext choiceContext, Player shuffler)
//     {
//         if (shuffler == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheAbacus;

hooks! { impl Hooks<RelicRef> for TheAbacus {
    fn after_shuffle(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (shuffler == Owner) { ... }`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let block = cx.relic_var(RelicId::TheAbacus, Var::Block);
        CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
}}

impl RelicBehavior for TheAbacus {}
