// PORT-STATUS: done
//! `Pael` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Pael.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Pael : AncientEventModel
// {
//     public override IEnumerable<EventOption> AllPossibleOptions => OptionPool1.Concat(OptionPool2).Concat(OptionPool3).Concat(new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[4] { PaelsClawOption, PaelsToothOption, PaelsLegionOption, PaelsGrowthOption }));
//     public override Color ButtonColor => new Color(0.03f, 0.08f, 0f, 0.75f);
//     public override Color DialogueColor => new Color("332C29");
//     private EventOption PaelsClawOption => RelicOption<PaelsClaw>();
//     private EventOption PaelsToothOption => RelicOption<PaelsTooth>();
//     private EventOption PaelsGrowthOption => RelicOption<PaelsGrowth>();
//     private EventOption PaelsLegionOption => RelicOption<PaelsLegion>();
//     private IEnumerable<EventOption> OptionPool1 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//     {
//         RelicOption<PaelsFlesh>(),
//         RelicOption<PaelsHorn>(),
//         RelicOption<PaelsTears>()
//     });
//     private List<EventOption> OptionPool2
//     {
//         get
//         {
//             int num = 1;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int index = 0;
//             span[index] = RelicOption<PaelsWing>();
//             return list;
//         }
//     }
//     private List<EventOption> OptionPool3
//     {
//         get
//         {
//             int num = 2;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int num2 = 0;
//             span[num2] = RelicOption<PaelsEye>();
//             num2++;
//             span[num2] = RelicOption<PaelsBlood>();
//             return list;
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
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Silent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("")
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
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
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
//                 [AncientEventModel.CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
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
//                 })
//             },
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[2]
//             {
//                 new AncientDialogue(""),
//                 new AncientDialogue("")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         EventOption eventOption = Rng.NextItem(OptionPool1);
//         List<EventOption> list = OptionPool2.ToList();
//         IReadOnlyList<CardModel> cards = Owner.Deck.Cards;
//         if (cards.Count((CardModel c) => ModelDb.Enchantment<Goopy>().CanEnchant(c)) >= 3)
//         {
//             list.Add(PaelsClawOption);
//         }
//         if (cards.Count((CardModel c) => c.IsRemovable) >= 5)
//         {
//             list.Add(PaelsToothOption);
//         }
//         list.AddRange(list);
//         list.Add(PaelsGrowthOption);
//         EventOption eventOption2 = Rng.NextItem(list);
//         List<EventOption> list2 = OptionPool3.ToList();
//         if (!Owner.HasEventPet())
//         {
//             list2.Add(PaelsLegionOption);
//         }
//         EventOption eventOption3 = Rng.NextItem(list2);
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3] { eventOption, eventOption2, eventOption3 });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::{count_enchantable, relic_options};

pub struct Pael;

// DROPPED: dialogue sets, colours, `AllPossibleOptions`.

/// `OptionPool1`
const OPTION_POOL_1: [RelicId; 3] = [RelicId::PaelsFlesh, RelicId::PaelsHorn, RelicId::PaelsTears];
/// `OptionPool2`
const OPTION_POOL_2: [RelicId; 1] = [RelicId::PaelsWing];
/// `OptionPool3`
const OPTION_POOL_3: [RelicId; 2] = [RelicId::PaelsEye, RelicId::PaelsBlood];

impl EventBehavior for Pael {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let option1 = event::with_rng(cx, |r| r.next_item(&OPTION_POOL_1)).expect("OptionPool1");
        let mut list: Vec<RelicId> = OPTION_POOL_2.to_vec();
        if count_enchantable(cx.g, event::owner(cx.g), EnchantmentId::Goopy) >= 3 {
            list.push(RelicId::PaelsClaw);
        }
        if cx.player(me).deck.iter().filter(|c| card::is_removable(cx.g, **c)).count() >= 5 {
            list.push(RelicId::PaelsTooth);
        }
        // `list.AddRange(list)`: every entry so far appears twice, Pael's Growth once.
        let copy = list.clone();
        list.extend(copy);
        list.push(RelicId::PaelsGrowth);
        let option2 = event::with_rng(cx, |r| r.next_item(&list)).expect("OptionPool2");
        let mut list2: Vec<RelicId> = OPTION_POOL_3.to_vec();
        if !run::has_event_pet(cx.g, me) {
            list2.push(RelicId::PaelsLegion);
        }
        let option3 = event::with_rng(cx, |r| r.next_item(&list2)).expect("OptionPool3");
        let options = relic_options(EventId::Pael, &[option1, option2, option3]);
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
