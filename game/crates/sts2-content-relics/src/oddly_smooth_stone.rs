// PORT-STATUS: done
//! `OddlySmoothStone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/OddlySmoothStone.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class OddlySmoothStone : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct OddlySmoothStone;

hooks! { impl Hooks<RelicRef> for OddlySmoothStone {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        helpers::apply_power_on_combat_room(cx, _me, room, RelicId::OddlySmoothStone, PowerId::DexterityPower, Var::DexterityPower)
    }
}}

impl RelicBehavior for OddlySmoothStone {}
