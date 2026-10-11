// PORT-STATUS: stub
//! `Permafrost` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Permafrost.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Permafrost : RelicModel
// {
//     private bool _activatedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     private bool ActivatedThisCombat
//     {
//         get
//         {
//             return _activatedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _activatedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(7m, ValueProp.Unpowered));
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         ActivatedThisCombat = false;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (CombatManager.Instance.IsInProgress && cardPlay.Card.Owner == Owner && cardPlay.Card.Type == CardType.Power && !ActivatedThisCombat)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//             ActivatedThisCombat = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Permafrost;

impl Hooks<RelicRef> for Permafrost {}

impl RelicBehavior for Permafrost {
    fn ported(&self) -> bool {
        false
    }
}
