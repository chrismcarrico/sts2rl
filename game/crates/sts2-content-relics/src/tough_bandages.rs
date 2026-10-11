// PORT-STATUS: stub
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

pub struct ToughBandages;

impl Hooks<RelicRef> for ToughBandages {}

impl RelicBehavior for ToughBandages {
    fn ported(&self) -> bool {
        false
    }
}
