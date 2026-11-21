// PORT-STATUS: done
//! `Vakuu` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Vakuu.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Vakuu : AncientEventModel
// {
//     private const string _visitsKey = "Visits";
//     public override Color ButtonColor => new Color(0.05f, 0.06f, 0.12f, 0.8f);
//     public override Color DialogueColor => new Color("3C1931");
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Visits", 0m));
//     public override IEnumerable<EventOption> AllPossibleOptions => Pool1.Concat(Pool2).Concat(Pool3);
//     private IEnumerable<EventOption> Pool1 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//     {
//         RelicOption<BloodSoakedRose>(),
//         RelicOption<WhisperingEarring>(),
//         RelicOption<Fiddle>()
//     });
//     private IEnumerable<EventOption> Pool2 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//     {
//         RelicOption<PreservedFog>(),
//         RelicOption<SereTalon>(),
//         RelicOption<DistinguishedCape>().ThatDecreasesMaxHp(9m)
//     });
//     private IEnumerable<EventOption> Pool3 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[4]
//     {
//         RelicOption<ChoicesParadox>(),
//         RelicOption<MusicBox>(),
//         RelicOption<LordsParasol>(),
//         RelicOption<JeweledMask>()
//     });
//     public override void CalculateVars()
//     {
//         base.CalculateVars();
//         if (LocalContext.IsMe(Owner))
//         {
//             int num = SaveManager.Instance.Progress.AncientStats.GetValueOrDefault(Id)?.GetVisitsAs(Owner.Character.Id) ?? 0;
//             DynamicVars["Visits"].BaseValue = num + 1;
//         }
//     }
//     protected override AncientDialogueSet DefineDialogues()
//     {
//         return new AncientDialogueSet
//         {
//             FirstVisitEverDialogue = new AncientDialogue(""),
//             CharacterDialogues = new Dictionary<string, IReadOnlyList<AncientDialogue>>
//             {
//                 [AncientEventModel.CharKey<Ironclad>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Silent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Defect>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 })
//             },
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//             {
//                 new AncientDialogue(""),
//                 new AncientDialogue(""),
//                 new AncientDialogue("")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = Pool1.ToList();
//         List<EventOption> list2 = Pool2.ToList();
//         List<EventOption> list3 = Pool3.ToList();
//         list.UnstableShuffle(Rng);
//         list2.UnstableShuffle(Rng);
//         list3.UnstableShuffle(Rng);
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             list[0],
//             list2[0],
//             list3[0]
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::relic_options;

pub struct Vakuu;

// DROPPED: dialogue sets, colours, `AllPossibleOptions`.
// DROPPED: `.ThatDecreasesMaxHp(9m)` on the Distinguished Cape option (`ThatWillKillPlayerIf`: the
// button flashes red; the max-HP loss itself is the relic's `AfterObtained`).

/// `Pool1`
const POOL_1: [RelicId; 3] = [RelicId::BloodSoakedRose, RelicId::WhisperingEarring, RelicId::Fiddle];
/// `Pool2`
const POOL_2: [RelicId; 3] = [RelicId::PreservedFog, RelicId::SereTalon, RelicId::DistinguishedCape];
/// `Pool3`
const POOL_3: [RelicId; 4] = [RelicId::ChoicesParadox, RelicId::MusicBox, RelicId::LordsParasol, RelicId::JeweledMask];

impl EventBehavior for Vakuu {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        // CanonicalVars
        event::set_var(cx.g, "Visits", dec!(0));
        // CalculateVars(): `AncientStats[Id].GetVisitsAs(character) + 1` from the progress save. The
        // simulator keeps no progress save, so the visit count is 0. The var is only read by text.
        // MP-OK: `if (LocalContext.IsMe(Owner))` around the visit count: the local save; display only.
        event::set_var(cx.g, "Visits", dec!(1));
        Ok(())
    }
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let mut list: Vec<RelicId> = POOL_1.to_vec();
        let mut list2: Vec<RelicId> = POOL_2.to_vec();
        let mut list3: Vec<RelicId> = POOL_3.to_vec();
        event::with_rng(cx, |r| r.shuffle(&mut list));
        event::with_rng(cx, |r| r.shuffle(&mut list2));
        event::with_rng(cx, |r| r.shuffle(&mut list3));
        let options = relic_options(EventId::Vakuu, &[list[0], list2[0], list3[0]]);
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
