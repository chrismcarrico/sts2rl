// PORT-STATUS: stub
//! `SwordOfJade` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SwordOfJade.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SwordOfJade : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwordOfJade;

impl Hooks<RelicRef> for SwordOfJade {}

impl RelicBehavior for SwordOfJade {
    fn ported(&self) -> bool {
        false
    }
}
