// PORT-STATUS: done
//! `DataDisk` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DataDisk.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DataDisk : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<FocusPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<FocusPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["FocusPower"].BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DataDisk;

hooks! { impl Hooks<RelicRef> for DataDisk {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.is_combat {
            let amount = cx.relic_var(RelicId::DataDisk, Var::FocusPower);
            PowerCmd::apply(cx, PowerId::FocusPower, cx.owner_creature(_me), amount, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for DataDisk {}
