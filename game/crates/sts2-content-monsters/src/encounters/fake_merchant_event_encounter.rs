// PORT-STATUS: done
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

impl EncounterBehavior for FakeMerchantEventEncounter {
    fn gold_reward_range(&self, _g: &Game) -> Option<(i32, i32)> {
        Some((300, 300))
    }

    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::FakeMerchantMonster, "merchant")]
    }
}
