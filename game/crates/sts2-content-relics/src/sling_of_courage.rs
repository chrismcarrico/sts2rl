// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for SlingOfCourage {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type == RoomType::Elite {
            let amount = cx.relic_var(RelicId::SlingOfCourage, Var::StrengthPower);
            PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(_me), amount, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for SlingOfCourage {}
