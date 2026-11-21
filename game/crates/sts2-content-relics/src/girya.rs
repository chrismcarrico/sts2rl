// PORT-STATUS: done
//! `Girya` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Girya.cs`
//
// Hooks overridden in C#: AfterRoomEntered, TryModifyRestSiteOptions
// Other overrides: Rarity, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Girya : RelicModel
// {
//     private int _timesLifted;
//     public const int maxLifts = 3;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => TimesLifted;
//     [SavedProperty]
//     public int TimesLifted
//     {
//         get
//         {
//             return _timesLifted;
//         }
//         set
//         {
//             AssertMutable();
//             _timesLifted = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (TimesLifted > 0 && room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, TimesLifted, Owner.Creature, null);
//         }
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (TimesLifted >= 3)
//         {
//             return false;
//         }
//         options.Add(new LiftRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct Girya;

/// `TimesLifted` (`[SavedProperty]`); incremented by `LiftRestSiteOption.OnSelect`.
pub const TIMES_LIFTED: usize = 0;
/// `maxLifts`
pub const MAX_LIFTS: i32 = 3;

hooks! { impl Hooks<RelicRef> for Girya {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        let times_lifted = cx.relic(me).unwrap().state[TIMES_LIFTED];
        if times_lifted > 0 && room.is_combat {
            PowerCmd::apply(cx, PowerId::StrengthPower, cx.owner_creature(me), Dec::from_i32(times_lifted), Some(cx.owner_creature(me)), None)?;
        }
        Ok(())
    }
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return ...;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[TIMES_LIFTED] >= MAX_LIFTS {
            return Ok(());
        }
        options.push(RestOption::Lift);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for Girya {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        g.relic(me).map(|r| r.state[TIMES_LIFTED])
    }
    /// `LiftRestSiteOption.OnSelect()`: `Owner.GetRelic<Girya>().TimesLifted++`
    fn on_rest_site_option(&self, cx: &mut Cx, me: RelicRef, option: RestOption) -> R {
        if option == RestOption::Lift {
            cx.relic_mut(me).unwrap().state[TIMES_LIFTED] += 1;
        }
        Ok(())
    }
}
