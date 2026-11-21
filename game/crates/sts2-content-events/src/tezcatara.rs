// PORT-STATUS: done
//! `Tezcatara` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Tezcatara.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Tezcatara : AncientEventModel
// {
//     public override IEnumerable<CharacterModel> AnyCharacterDialogueBlacklist => new _003C_003Ez__ReadOnlySingleElementList<CharacterModel>(ModelDb.Character<Defect>());
//     public override Color ButtonColor => new Color(0.08f, 0.04f, 0f, 0.75f);
//     public override Color DialogueColor => new Color("33251E");
//     public override IEnumerable<EventOption> AllPossibleOptions
//     {
//         get
//         {
//             List<EventOption>[] array = new List<EventOption>[4] { OptionPool1, OptionPool2, OptionPool3, null };
//             int num = 1;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int index = 0;
//             span[index] = NutritiousSoupOption;
//             array[3] = list;
//             return array.SelectMany((List<EventOption> x) => x);
//         }
//     }
//     private EventOption NutritiousSoupOption => RelicOption<NutritiousSoup>();
//     private List<EventOption> OptionPool1
//     {
//         get
//         {
//             int num = 2;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int num2 = 0;
//             span[num2] = RelicOption<VeryHotCocoa>();
//             num2++;
//             span[num2] = RelicOption<YummyCookie>();
//             return list;
//         }
//     }
//     private List<EventOption> OptionPool2
//     {
//         get
//         {
//             int num = 3;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int num2 = 0;
//             span[num2] = RelicOption<BiiigHug>();
//             num2++;
//             span[num2] = RelicOption<Storybook>();
//             num2++;
//             span[num2] = RelicOption<ToastyMittens>();
//             return list;
//         }
//     }
//     private List<EventOption> OptionPool3
//     {
//         get
//         {
//             int num = 4;
//             List<EventOption> list = new List<EventOption>(num);
//             CollectionsMarshal.SetCount(list, num);
//             Span<EventOption> span = CollectionsMarshal.AsSpan(list);
//             int num2 = 0;
//             span[num2] = RelicOption<GoldenCompass>();
//             num2++;
//             span[num2] = RelicOption<PumpkinCandle>();
//             num2++;
//             span[num2] = RelicOption<ToyBox>();
//             num2++;
//             span[num2] = RelicOption<SealOfGold>();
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
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[2]
//             {
//                 new AncientDialogue(""),
//                 new AncientDialogue("")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = OptionPool1.ToList();
//         if (Owner.Deck.Cards.Any((CardModel c) => c.Tags.Contains(CardTag.Strike) && c.Rarity == CardRarity.Basic))
//         {
//             list.Add(NutritiousSoupOption);
//         }
//         EventOption eventOption = Rng.NextItem(list);
//         EventOption eventOption2 = Rng.NextItem(OptionPool2);
//         EventOption eventOption3 = Rng.NextItem(OptionPool3);
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3] { eventOption, eventOption2, eventOption3 });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::relic_options;

pub struct Tezcatara;

// DROPPED: dialogue sets (and `AnyCharacterDialogueBlacklist`), colours, `AllPossibleOptions`.

/// `OptionPool1`
const OPTION_POOL_1: [RelicId; 2] = [RelicId::VeryHotCocoa, RelicId::YummyCookie];
/// `OptionPool2`
const OPTION_POOL_2: [RelicId; 3] = [RelicId::BiiigHug, RelicId::Storybook, RelicId::ToastyMittens];
/// `OptionPool3`
const OPTION_POOL_3: [RelicId; 4] = [RelicId::GoldenCompass, RelicId::PumpkinCandle, RelicId::ToyBox, RelicId::SealOfGold];

impl EventBehavior for Tezcatara {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let mut list: Vec<RelicId> = OPTION_POOL_1.to_vec();
        if cx.player(me).deck.iter().any(|c| {
            let c = cx.card(*c);
            c.tags().contains(Tags::STRIKE) && c.rarity() == CardRarity::Basic
        }) {
            list.push(RelicId::NutritiousSoup);
        }
        let option1 = event::with_rng(cx, |r| r.next_item(&list)).expect("OptionPool1");
        let option2 = event::with_rng(cx, |r| r.next_item(&OPTION_POOL_2)).expect("OptionPool2");
        let option3 = event::with_rng(cx, |r| r.next_item(&OPTION_POOL_3)).expect("OptionPool3");
        let options = relic_options(EventId::Tezcatara, &[option1, option2, option3]);
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
