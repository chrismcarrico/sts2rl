// PORT-STATUS: blocked
//! `FakeMerchantEventEncounter` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/FakeMerchantEventEncounter.cs`
//
// Other overrides: RoomType, HasScene, HasCustomBackground, Slots, AllPossibleMonsters, MinGoldReward, MaxGoldReward, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class FakeMerchantEventEncounter : EncounterModel
// {
//     private const string _merchantSlot = "merchant";
//     public override RoomType RoomType => RoomType.Monster;
//     public override bool HasScene => true;
//     protected override bool HasCustomBackground => true;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlySingleElementList<string>("merchant");
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlySingleElementList<MonsterModel>(ModelDb.Monster<FakeMerchantMonster>());
//     public override int MinGoldReward => 300;
//     public override int MaxGoldReward => 300;
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<FakeMerchantMonster>().ToMutable(), "merchant"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeMerchantEventEncounter;

// BLOCKED(core): encounter-gold-reward. `MinGoldReward => 300` / `MaxGoldReward => 300` override the room-type
// default (10..20 for a Monster room, x0.75 at Poverty); `rewards::encounter_gold_range` only knows the room type.

impl EncounterBehavior for FakeMerchantEventEncounter {
    fn ported(&self) -> bool {
        false
    }

    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::FakeMerchantMonster, "merchant")]
    }
}
