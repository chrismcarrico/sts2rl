// PORT-STATUS: done
//! `Nonupeipe` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Nonupeipe.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Nonupeipe : AncientEventModel
// {
//     private const string _sfxEeked = "event:/sfx/npcs/nonupeipe/nonupeipe_eeked";
//     private const string _sfxWelcome = "event:/sfx/npcs/nonupeipe/nonupeipe_welcome";
//     private const string _sfxGrossedOut = "event:/sfx/npcs/nonupeipe/nonupeipe_grossed_out";
//     private const string _sfxGiggle = "event:/sfx/npcs/nonupeipe/nonupeipe_giggle";
//     public override Color ButtonColor => new Color(0f, 0.1f, 0.16f, 0.75f);
//     public override Color DialogueColor => new Color("0A494D");
//     public override IEnumerable<EventOption> AllPossibleOptions => OptionPool.Concat(new _003C_003Ez__ReadOnlySingleElementList<EventOption>(BeautifulBraceletEventOption));
//     protected override IEnumerable<DynamicVar> CanonicalVars => Array.Empty<DynamicVar>();
//     private IEnumerable<EventOption> OptionPool => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[9]
//     {
//         RelicOption<BlessedAntler>(),
//         RelicOption<BrilliantScarf>(),
//         RelicOption<DelicateFrond>(),
//         RelicOption<DiamondDiadem>(),
//         RelicOption<FurCoat>(),
//         RelicOption<Glitter>(),
//         RelicOption<JewelryBox>(),
//         RelicOption<LoomingFruit>(),
//         RelicOption<SignetRing>()
//     });
//     private EventOption BeautifulBraceletEventOption => RelicOption<BeautifulBracelet>();
//     protected override Color EventButtonColor => new Color("000000BF");
//     protected override AncientDialogueSet DefineDialogues()
//     {
//         return new AncientDialogueSet
//         {
//             FirstVisitEverDialogue = new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome"),
//             CharacterDialogues = new Dictionary<string, IReadOnlyList<AncientDialogue>>
//             {
//                 [AncientEventModel.CharKey<Ironclad>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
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
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_grossed_out", "", "event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_giggle")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_eeked", "", "event:/sfx/npcs/nonupeipe/nonupeipe_eeked")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Defect>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_giggle", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "event:/sfx/npcs/nonupeipe/nonupeipe_eeked")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_grossed_out", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "event:/sfx/npcs/nonupeipe/nonupeipe_eeked")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_grossed_out", "")
//                     {
//                         VisitIndex = 4
//                     }
//                 })
//             },
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[2]
//             {
//                 new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_welcome"),
//                 new AncientDialogue("event:/sfx/npcs/nonupeipe/nonupeipe_eeked")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = OptionPool.ToList();
//         if (Owner.Deck.Cards.Count(ModelDb.Enchantment<Swift>().CanEnchant) >= 4)
//         {
//             list.Add(BeautifulBraceletEventOption);
//         }
//         list.UnstableShuffle(Rng);
//         return list.Take(3).ToList();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::{count_enchantable, relic_options};

pub struct Nonupeipe;

// DROPPED: dialogue sets, colours, audio, `AllPossibleOptions`. `CanonicalVars` is empty.

/// `OptionPool`
const OPTION_POOL: [RelicId; 9] = [
    RelicId::BlessedAntler,
    RelicId::BrilliantScarf,
    RelicId::DelicateFrond,
    RelicId::DiamondDiadem,
    RelicId::FurCoat,
    RelicId::Glitter,
    RelicId::JewelryBox,
    RelicId::LoomingFruit,
    RelicId::SignetRing,
];

impl EventBehavior for Nonupeipe {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let mut list: Vec<RelicId> = OPTION_POOL.to_vec();
        if count_enchantable(cx.g, event::owner(cx.g), EnchantmentId::Swift) >= 4 {
            list.push(RelicId::BeautifulBracelet);
        }
        event::with_rng(cx, |r| r.shuffle(&mut list));
        list.truncate(3);
        let options = relic_options(EventId::Nonupeipe, &list);
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
