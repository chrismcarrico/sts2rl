// PORT-STATUS: done
//! `IntimidatingHelmet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/IntimidatingHelmet.cs`
//
// Hooks overridden in C#: BeforeCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class IntimidatingHelmet : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new BlockVar(4m, ValueProp.Unpowered),
//         new EnergyVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && cardPlay.Resources.EnergyValue >= DynamicVars.Energy.IntValue)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct IntimidatingHelmet;

hooks! { impl Hooks<RelicRef> for IntimidatingHelmet {
    fn before_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(_me) && play.resources.energy_value >= cx.relic_var(RelicId::IntimidatingHelmet, Var::Energy).trunc_i32() {
            let block = cx.relic_var(RelicId::IntimidatingHelmet, Var::Block);
            CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for IntimidatingHelmet {}
