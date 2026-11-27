// PORT-STATUS: done
//! `Vajra` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Vajra.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Vajra : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct Vajra;

hooks! { impl Hooks<RelicRef> for Vajra {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        helpers::apply_power_on_combat_room(cx, _me, room, RelicId::Vajra, PowerId::StrengthPower, Var::StrengthPower)
    }
}}

impl RelicBehavior for Vajra {}
