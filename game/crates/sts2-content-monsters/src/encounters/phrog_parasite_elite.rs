// PORT-STATUS: done
//! `PhrogParasiteElite` (encounter). C# source: `src/MegaCrit.Sts2.Core.Models.Encounters/PhrogParasiteElite.cs`
//
// Other overrides: RoomType, Slots, HasScene, AllPossibleMonsters, ExtraAssetPaths, GenerateMonsters
//
// namespace MegaCrit.Sts2.Core.Models.Encounters;
// public sealed class PhrogParasiteElite : EncounterModel
// {
//     private const string _wrigglerSlotPrefix = "wriggler";
//     private const string _phrogSlot = "phrog";
//     public override RoomType RoomType => RoomType.Elite;
//     public override IReadOnlyList<string> Slots => new _003C_003Ez__ReadOnlyArray<string>(new string[5] { "phrog", "wriggler1", "wriggler2", "wriggler3", "wriggler4" });
//     public override bool HasScene => true;
//     public override IEnumerable<MonsterModel> AllPossibleMonsters => new _003C_003Ez__ReadOnlyArray<MonsterModel>(new MonsterModel[2]
//     {
//         ModelDb.Monster<PhrogParasite>(),
//         ModelDb.Monster<Wriggler>()
//     });
//     public override IEnumerable<string> ExtraAssetPaths => new _003C_003Ez__ReadOnlySingleElementList<string>(ModelDb.Card<Infection>().OverlayPath);
//     public static string GetWrigglerSlotName(int index)
//     {
//         return $"{"wriggler"}{index + 1}";
//     }
//     protected override IReadOnlyList<(MonsterModel, string?)> GenerateMonsters()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<(MonsterModel, string)>((ModelDb.Monster<PhrogParasite>().ToMutable(), "phrog"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhrogParasiteElite;

// `GetWrigglerSlotName(index)` = "wriggler{index + 1}" is used by `InfestedPower` (inlined there: content crates do not depend on each other).

impl EncounterBehavior for PhrogParasiteElite {
    fn generate_monsters(&self, _g: &Game, _rng: &mut Rng) -> Vec<Spawn> {
        vec![Spawn::at(MonsterId::PhrogParasite, "phrog")]
    }
}
