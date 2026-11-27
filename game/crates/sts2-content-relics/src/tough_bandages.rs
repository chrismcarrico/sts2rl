// PORT-STATUS: done
//! `ToughBandages` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToughBandages.cs`
//
// Hooks overridden in C#: AfterCardDiscarded
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToughBandages : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(3m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardDiscarded(PlayerChoiceContext choiceContext, CardModel card)
//     {
//         if (card.Owner == Owner && Owner.Creature.Side == Owner.Creature.CombatState.CurrentSide)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `DynamicVars.Block.Props`
fn block_props() -> ValueProp {
    RelicId::ToughBandages.def().vars.iter().find(|v| v.key == Var::Block).expect("Block var").props
}

pub struct ToughBandages;

hooks! { impl Hooks<RelicRef> for ToughBandages {
    fn after_card_discarded(&self, cx: &mut Cx, _me: RelicRef, card: CardUid) -> R {
        let p = cx.owner_creature(_me);
        // MP: `card.Owner == Owner && Owner.Creature.Side == CurrentSide`
        if cx.card(card).owner == cx.owner(_me) && cx.creature(p).side == cx.combat().side {
            let block = cx.relic_var(RelicId::ToughBandages, Var::Block);
            CreatureCmd::gain_block(cx, p, block, block_props(), None)?;
        }
        Ok(())
    }

}}

impl RelicBehavior for ToughBandages {}
