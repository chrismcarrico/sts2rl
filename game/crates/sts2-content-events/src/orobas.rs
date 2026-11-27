// PORT-STATUS: done
//! `Orobas` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Orobas.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Orobas : AncientEventModel
// {
//     private const float _prismaticOdds = 0.3333333f;
//     public override Color ButtonColor => new Color(0.05f, 0f, 0.1f, 0.35f);
//     public override Color DialogueColor => new Color("5C5F7A");
//     public override IEnumerable<EventOption> AllPossibleOptions => new IEnumerable<EventOption>[5]
//     {
//         OptionPool1,
//         OptionPool2,
//         OptionPool3,
//         SeaGlassOptions,
//         new _003C_003Ez__ReadOnlySingleElementList<EventOption>(PrismaticGemOption)
//     }.SelectMany((IEnumerable<EventOption> x) => x);
//     private IEnumerable<EventOption> OptionPool1 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//     {
//         RelicOption<ElectricShrymp>(),
//         RelicOption<GlassEye>(),
//         RelicOption<SandCastle>()
//     });
//     private IEnumerable<EventOption> OptionPool2 => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//     {
//         RelicOption<AlchemicalCoffer>(),
//         RelicOption<Driftwood>(),
//         RelicOption<RadiantPearl>()
//     });
//     private IEnumerable<EventOption> SeaGlassOptions
//     {
//         get
//         {
//             List<EventOption> list = new List<EventOption>();
//             foreach (CharacterModel allCharacter in ModelDb.AllCharacters)
//             {
//                 SeaGlass seaGlass = (SeaGlass)ModelDb.Relic<SeaGlass>().ToMutable();
//                 seaGlass.CharacterId = allCharacter.Id;
//                 list.Add(RelicOption(seaGlass));
//             }
//             return list;
//         }
//     }
//     private EventOption PrismaticGemOption => RelicOption<PrismaticGem>();
//     private IEnumerable<EventOption> OptionPool3
//     {
//         get
//         {
//             List<EventOption> list = new List<EventOption>();
//             TouchOfOrobas touchOfOrobas = (TouchOfOrobas)ModelDb.Relic<TouchOfOrobas>().ToMutable();
//             if (Owner != null)
//             {
//                 if (touchOfOrobas.SetupForPlayer(Owner))
//                 {
//                     list.Add(RelicOption(touchOfOrobas));
//                 }
//             }
//             else
//             {
//                 list.Add(RelicOption(touchOfOrobas));
//             }
//             ArchaicTooth archaicTooth = (ArchaicTooth)ModelDb.Relic<ArchaicTooth>().ToMutable();
//             if (Owner != null)
//             {
//                 if (archaicTooth.SetupForPlayer(Owner))
//                 {
//                     list.Add(RelicOption(archaicTooth));
//                 }
//             }
//             else
//             {
//                 list.Add(RelicOption(archaicTooth));
//             }
//             if (list.Count == 0)
//             {
//                 list.Add(new EventOption(this, null, "OROBAS.pages.INITIAL.options.OPTION_POOL_3_LOCKED"));
//             }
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
//                     new AncientDialogue("", "")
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
//         CharacterModel character = Owner.Character;
//         CharacterModel characterModel = Rng.NextItem(Owner.UnlockState.Characters.Where((CharacterModel c) => c.Id != character.Id));
//         if (characterModel == null)
//         {
//             characterModel = character;
//         }
//         List<EventOption> list = OptionPool1.ToList();
//         EventOption item;
//         if (Rng.NextFloat() < 0.3333333f)
//         {
//             item = PrismaticGemOption;
//         }
//         else
//         {
//             SeaGlass seaGlass = (SeaGlass)ModelDb.Relic<SeaGlass>().ToMutable();
//             seaGlass.CharacterId = characterModel.Id;
//             item = RelicOption(seaGlass);
//         }
//         list.Add(item);
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             Rng.NextItem(list),
//             Rng.NextItem(OptionPool2),
//             Rng.NextItem(OptionPool3)
//         });
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::relic_options;
use sts2_core::shared::relics::{archaic_tooth, sea_glass, touch_of_orobas};

pub struct Orobas;

// DROPPED: dialogue sets, colours, `AllPossibleOptions` (and `SeaGlassOptions`, which only it uses).

/// `_prismaticOdds`
const PRISMATIC_ODDS: f32 = 0.3333333;

/// `OptionPool1`
const OPTION_POOL_1: [RelicId; 3] = [RelicId::ElectricShrymp, RelicId::GlassEye, RelicId::SandCastle];
/// `OptionPool2`
const OPTION_POOL_2: [RelicId; 3] = [RelicId::AlchemicalCoffer, RelicId::Driftwood, RelicId::RadiantPearl];

/// `OptionPool3`
fn option_pool_3(g: &Game) -> Vec<EventOption> {
    let me = event::owner(g);
    let mut list = Vec::new();
    if let Some(state) = touch_of_orobas::setup_for_player(g, me) {
        list.push(event::relic_option(EventId::Orobas, RelicId::TouchOfOrobas, "INITIAL").with_relic_state(state));
    }
    // `ArchaicTooth.SetupForPlayer(player)`: true when the deck has a transcendence starter card.
    // The C# also builds the transformed card to fill `StarterCard` / `AncientCard`, which only feed
    // the relic's description (the relic's port keeps no slots and recomputes both when obtained).
    if archaic_tooth::transcendence_starter_card(g, me).is_some() {
        list.push(event::relic_option(EventId::Orobas, RelicId::ArchaicTooth, "INITIAL"));
    }
    if list.is_empty() {
        list.push(EventOption::locked("OROBAS.pages.INITIAL.options.OPTION_POOL_3_LOCKED"));
    }
    list
}

impl EventBehavior for Orobas {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let character = cx.player(me).character;
        // `Owner.UnlockState.Characters.Where(c => c.Id != character.Id)`
        let others: Vec<CharacterId> = run::unlocked_characters().iter().copied().filter(|c| *c != character).collect();
        let character_model = event::with_rng(cx, |r| r.next_item(&others)).unwrap_or(character);
        let mut list = relic_options(EventId::Orobas, &OPTION_POOL_1);
        let item = if event::with_rng(cx, |r| r.next_float(1.0)) < PRISMATIC_ODDS {
            event::relic_option(EventId::Orobas, RelicId::PrismaticGem, "INITIAL")
        } else {
            event::relic_option(EventId::Orobas, RelicId::SeaGlass, "INITIAL").with_relic_state(sea_glass::state_for(character_model))
        };
        list.push(item);
        let i1 = event::with_rng(cx, |r| r.next_index(list.len())).expect("OptionPool1");
        let option2 = event::with_rng(cx, |r| r.next_item(&OPTION_POOL_2)).expect("OptionPool2");
        let pool3 = option_pool_3(cx.g);
        let i3 = event::with_rng(cx, |r| r.next_index(pool3.len())).expect("OptionPool3");
        let options = vec![list[i1].clone(), event::relic_option(EventId::Orobas, option2, "INITIAL"), pool3[i3].clone()];
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
