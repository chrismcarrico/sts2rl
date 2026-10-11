// PORT-STATUS: stub
//! `SlingOfCourage` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SlingOfCourage.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SlingOfCourage : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room.RoomType == RoomType.Elite)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SlingOfCourage;

impl Hooks<RelicRef> for SlingOfCourage {}

impl RelicBehavior for SlingOfCourage {
    fn ported(&self) -> bool {
        false
    }
}
