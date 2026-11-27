// PORT-STATUS: done
//! `FakeVenerableTeaSet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeVenerableTeaSet.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterEnergyReset
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeVenerableTeaSet : RelicModel
// {
//     private bool _gainEnergyInNextCombat;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     [SavedProperty]
//     public bool GainEnergyInNextCombat
//     {
//         get
//         {
//             return _gainEnergyInNextCombat;
//         }
//         set
//         {
//             AssertMutable();
//             if (_gainEnergyInNextCombat != value)
//             {
//                 _gainEnergyInNextCombat = value;
//                 Status = (_gainEnergyInNextCombat ? RelicStatus.Active : RelicStatus.Normal);
//             }
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is RestSiteRoom))
//         {
//             return Task.CompletedTask;
//         }
//         GainEnergyInNextCombat = true;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterEnergyReset(Player player)
//     {
//         if (Owner == player && GainEnergyInNextCombat)
//         {
//             Flash();
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             GainEnergyInNextCombat = false;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeVenerableTeaSet;

/// `GainEnergyInNextCombat` (`[SavedProperty]`)
pub const GAIN_ENERGY_IN_NEXT_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for FakeVenerableTeaSet {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type != RoomType::RestSite {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[GAIN_ENERGY_IN_NEXT_COMBAT] = 1;
        Ok(())
    }
    fn after_energy_reset(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (Owner == player && GainEnergyInNextCombat)`
        if cx.owner(me) == player && cx.relic(me).expect("relic").state[GAIN_ENERGY_IN_NEXT_COMBAT] != 0 {
            PlayerCmd::gain_energy(cx, cx.owner(me), cx.relic_var(RelicId::FakeVenerableTeaSet, Var::Energy))?;
            cx.relic_mut(me).expect("relic").state[GAIN_ENERGY_IN_NEXT_COMBAT] = 0;
        }
        Ok(())
    }
}}

impl RelicBehavior for FakeVenerableTeaSet {}
