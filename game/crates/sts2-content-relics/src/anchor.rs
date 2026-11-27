// PORT-STATUS: done
//! `Anchor` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Anchor.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Anchor : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(10m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeCombatStart()
//     {
//         Flash();
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Anchor;

hooks! { impl Hooks<RelicRef> for Anchor {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let block = cx.relic_var(RelicId::Anchor, Var::Block);
        CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
}}

impl RelicBehavior for Anchor {}
