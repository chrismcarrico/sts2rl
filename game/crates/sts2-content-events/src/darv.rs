// PORT-STATUS: done
//! `Darv` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Darv.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Darv : AncientEventModel
// {
//     private struct ValidRelicSet
//     {
//         public readonly Func<Player, bool> filter;
//         public readonly RelicModel[] relics;
//         public ValidRelicSet(Func<Player, bool> filter, RelicModel[] relics)
//         {
//             this.filter = filter;
//             this.relics = relics;
//         }
//         public ValidRelicSet(RelicModel[] relics)
//         {
//             filter = (Player _) => true;
//             this.relics = relics;
//         }
//     }
//     private const string _sfxExcited = "event:/sfx/npcs/darv/darv_excited";
//     private const string _sfxOuttaTheWay = "event:/sfx/npcs/darv/darv_outta_the_way";
//     private const string _sfxFear = "event:/sfx/npcs/darv/darv_fear";
//     private const string _sfxPain = "event:/sfx/npcs/darv/darv_pain";
//     private const string _sfxEndeared = "event:/sfx/npcs/darv/darv_endeared";
//     private const string _sfxIntroduction = "event:/sfx/npcs/darv/darv_introduction";
//     private static readonly List<ValidRelicSet> _validRelicSets;
//     public override Color ButtonColor => new Color(0.06f, 0f, 0.08f, 0.5f);
//     public override Color DialogueColor => new Color("512E66");
//     public override IEnumerable<EventOption> AllPossibleOptions => (from r in _validRelicSets.SelectMany((ValidRelicSet s) => s.relics)
//         select RelicOption(r.ToMutable())).Concat(new _003C_003Ez__ReadOnlySingleElementList<EventOption>(RelicOption<DustyTome>()));
//     protected override AncientDialogueSet DefineDialogues()
//     {
//         return new AncientDialogueSet
//         {
//             FirstVisitEverDialogue = new AncientDialogue("event:/sfx/npcs/darv/darv_introduction"),
//             CharacterDialogues = new Dictionary<string, IReadOnlyList<AncientDialogue>>
//             {
//                 [AncientEventModel.CharKey<Ironclad>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_endeared")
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
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_excited")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_pain", "", "event:/sfx/npcs/darv/darv_outta_the_way")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Defect>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction", "")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_endeared")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_fear", "", "event:/sfx/npcs/darv/darv_fear")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction", "", "event:/sfx/npcs/darv/darv_excited")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_endeared")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_excited", "", "event:/sfx/npcs/darv/darv_fear")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction", "", "event:/sfx/npcs/darv/darv_excited")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_introduction")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/darv/darv_excited", "", "event:/sfx/npcs/darv/darv_pain")
//                     {
//                         VisitIndex = 4
//                     }
//                 })
//             },
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[2]
//             {
//                 new AncientDialogue("event:/sfx/npcs/darv/darv_excited"),
//                 new AncientDialogue("event:/sfx/npcs/darv/darv_outta_the_way")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> source = (from rs in _validRelicSets
//             where rs.filter(Owner)
//             select RelicOption(Rng.NextItem(rs.relics).ToMutable())).ToList().UnstableShuffle(Rng);
//         List<EventOption> list;
//         if (Rng.NextBool())
//         {
//             list = source.Take(2).ToList();
//             DustyTome dustyTome = (DustyTome)ModelDb.Relic<DustyTome>().ToMutable();
//             if (Owner != null)
//             {
//                 dustyTome.SetupForPlayer(Owner);
//             }
//             list.Add(RelicOption(dustyTome));
//         }
//         else
//         {
//             list = source.Take(3).ToList();
//         }
//         return list;
//     }
//     static Darv()
//     {
//         int num = 9;
//         List<ValidRelicSet> list = new List<ValidRelicSet>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<ValidRelicSet> span = CollectionsMarshal.AsSpan(list);
//         int num2 = 0;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<Astrolabe>() });
//         num2++;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<BlackStar>() });
//         num2++;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<CallingBell>() });
//         num2++;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<EmptyCage>() });
//         num2++;
//         span[num2] = new ValidRelicSet((Player owner) => !owner.RunState.Modifiers.Any((ModifierModel m) => m.ClearsPlayerDeck), new RelicModel[1] { ModelDb.Relic<PandorasBox>() });
//         num2++;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<RunicPyramid>() });
//         num2++;
//         span[num2] = new ValidRelicSet(new RelicModel[1] { ModelDb.Relic<SneckoEye>() });
//         num2++;
//         span[num2] = new ValidRelicSet((Player owner) => owner.RunState.CurrentActIndex == 1, new RelicModel[2]
//         {
//             ModelDb.Relic<Ectoplasm>(),
//             ModelDb.Relic<Sozu>()
//         });
//         num2++;
//         span[num2] = new ValidRelicSet((Player owner) => owner.RunState.CurrentActIndex == 2, new RelicModel[2]
//         {
//             ModelDb.Relic<PhilosophersStone>(),
//             ModelDb.Relic<VelvetChoker>()
//         });
//         _validRelicSets = list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::relic_options;
use sts2_core::shared::relics::dusty_tome;

pub struct Darv;

// DROPPED: dialogue sets, colours, audio, `AllPossibleOptions`.

/// `ValidRelicSet.filter`
#[derive(Clone, Copy)]
enum Filter {
    /// `_ => true`
    Always,
    /// `!owner.RunState.Modifiers.Any(m => m.ClearsPlayerDeck)`: a run never has modifiers.
    NoDeckClearingModifier,
    /// `owner.RunState.CurrentActIndex == n`
    ActIndex(i32),
}

/// `_validRelicSets`
const VALID_RELIC_SETS: [(Filter, &[RelicId]); 9] = [
    (Filter::Always, &[RelicId::Astrolabe]),
    (Filter::Always, &[RelicId::BlackStar]),
    (Filter::Always, &[RelicId::CallingBell]),
    (Filter::Always, &[RelicId::EmptyCage]),
    (Filter::NoDeckClearingModifier, &[RelicId::PandorasBox]),
    (Filter::Always, &[RelicId::RunicPyramid]),
    (Filter::Always, &[RelicId::SneckoEye]),
    (Filter::ActIndex(1), &[RelicId::Ectoplasm, RelicId::Sozu]),
    (Filter::ActIndex(2), &[RelicId::PhilosophersStone, RelicId::VelvetChoker]),
];

impl EventBehavior for Darv {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let act_index = cx.act_index as i32;
        let mut source: Vec<RelicId> = Vec::new();
        for (filter, relics) in VALID_RELIC_SETS {
            let pass = match filter {
                Filter::Always | Filter::NoDeckClearingModifier => true,
                Filter::ActIndex(n) => act_index == n,
            };
            if pass {
                // One draw per passing set, also for the one-element sets.
                source.push(event::with_rng(cx, |r| r.next_item(relics)).expect("relic set"));
            }
        }
        event::with_rng(cx, |r| r.shuffle(&mut source));
        let options = if event::with_rng(cx, |r| r.next_bool()) {
            let mut list = relic_options(EventId::Darv, &source[..2]);
            // `dustyTome.SetupForPlayer(Owner)` draws from `PlayerRng.Rewards` here, when the options are built.
            let state = dusty_tome::state_for(dusty_tome::setup_for_player(cx.g, me));
            list.push(event::relic_option(EventId::Darv, RelicId::DustyTome, "INITIAL").with_relic_state(state));
            list
        } else {
            relic_options(EventId::Darv, &source[..3])
        };
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
