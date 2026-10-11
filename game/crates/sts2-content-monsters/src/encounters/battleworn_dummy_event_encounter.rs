// PORT-STATUS: blocked
//! `BattlewornDummyEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/BattlewornDummyEventEncounter.cs`
//
// Other overrides: RoomType, ShouldGiveRewards, AllPossibleMonsters, GenerateMonsters, SaveCustomState, LoadCustomState
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class BattlewornDummyEventEncounter : EncounterModel
// {
//     public enum DummySetting
//     {
//         None,
//         Setting1,
//         Setting2,
//         Setting3
//     }
//     private const string _settingKey = "Setting";
//     private const string _ranOutOfTimeKey = "RanOutOfTime";
//     private DummySetting _setting;
//     private bool _ranOutOfTime;
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool ShouldGiveRewards => false;
//     public DummySetting Setting
//     {
//         get
//         {
//             return _setting;
//         }
//         set
//         {
//             AssertMutable();
//             _setting = value;
//         }
//     }
//     public bool RanOutOfTime
//     {
//         get
//         {
//             return _ranOutOfTime;
//         }
//         set
//         {
//             AssertMutable();
//             _ranOutOfTime = value;
//         }
//     }
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[3]
//     {
//         ModelDb.Monster<BattleFriendV1>(),
//         ModelDb.Monster<BattleFriendV2>(),
//         ModelDb.Monster<BattleFriendV3>()
//     });
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>(((Setting switch
//         {
//             DummySetting.Setting1 => (MonsterModel)ModelDb.Monster<BattleFriendV1>(),
//             DummySetting.Setting2 => ModelDb.Monster<BattleFriendV2>(),
//             DummySetting.Setting3 => ModelDb.Monster<BattleFriendV3>(),
//             _ => throw new InvalidOperationException("Setting must be set!"),
//         }).ToMutable(), null));
//     }
//     public override Dictionary<string, string> SaveCustomState()
//     {
//         return new Dictionary<string, string>
//         {
//             ["Setting"] = Setting.ToString(),
//             ["RanOutOfTime"] = RanOutOfTime.ToString()
//         };
//     }
//     public override void LoadCustomState(Dictionary<string, string> state)
//     {
//         Setting = Enum.Parse<DummySetting>(state["Setting"]);
//         RanOutOfTime = bool.Parse(state["RanOutOfTime"]);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BattlewornDummyEventEncounter;

/// `Setting` (`DummySetting`: 0 None, 1..3), in `Combat::encounter_state`.
pub const SETTING: usize = 0;
/// `RanOutOfTime`, in `Combat::encounter_state` (written by `BattlewornDummyTimeLimitPower`).
pub const RAN_OUT_OF_TIME: usize = 1;

impl EncounterBehavior for BattlewornDummyEventEncounter {
    fn ported(&self) -> bool {
        false
    }

    fn generate_monsters(&self, g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        // BLOCKED(core): encounter-instance-state. The event sets `Setting` on the encounter instance before the
        // combat starts and reads `RanOutOfTime` after it ends; `Combat::encounter_state` is created zeroed inside
        // `start_combat`, so nothing can set it before this call and the C# "Setting must be set!" throw is reached.
        let monster = match g.combat().encounter_state[SETTING] {
            1 => MonsterId::BattleFriendV1,
            2 => MonsterId::BattleFriendV2,
            3 => MonsterId::BattleFriendV3,
            _ => panic!("Setting must be set!"),
        };
        vec![Spawn::new(monster)]
    }

    fn should_give_rewards(&self) -> bool {
        false
    }
}

// DROPPED: SaveCustomState / LoadCustomState: save-file serialization of the two fields.
