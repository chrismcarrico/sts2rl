// PORT-STATUS: done
//! `Tanx` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Tanx.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public class Tanx : AncientEventModel
// {
//     private const string _sfxLaugh = "event:/sfx/npcs/tanx/tanx_laugh";
//     private const string _sfxRoar = "event:/sfx/npcs/tanx/tanx_roar";
//     private const string _sfxCuriosity = "event:/sfx/npcs/tanx/tanx_curiosity";
//     private const int _triBoomerangCount = 3;
//     public override Color ButtonColor => new Color(0.05f, 0.02f, 0f, 0.5f);
//     public override Color DialogueColor => new Color("731717");
//     public override IEnumerable<EventOption> AllPossibleOptions => BaseOptionPool.Append(TriBoomerangOption);
//     private IEnumerable<EventOption> BaseOptionPool => new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[9]
//     {
//         RelicOption<Claws>(),
//         RelicOption<Crossbow>(),
//         RelicOption<IronClub>(),
//         RelicOption<MeatCleaver>(),
//         RelicOption<Sai>(),
//         RelicOption<SpikedGauntlets>(),
//         RelicOption<TanxsWhistle>(),
//         RelicOption<ThrowingAxe>(),
//         RelicOption<WarHammer>()
//     });
//     private EventOption TriBoomerangOption => RelicOption<TriBoomerang>();
//     protected override AncientDialogueSet DefineDialogues()
//     {
//         return new AncientDialogueSet
//         {
//             FirstVisitEverDialogue = new AncientDialogue("event:/sfx/npcs/tanx/tanx_laugh"),
//             CharacterDialogues = new Dictionary<string, IReadOnlyList<AncientDialogue>>
//             {
//                 [AncientEventModel.CharKey<Ironclad>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_laugh")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_laugh")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Silent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_curiosity")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_curiosity")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Defect>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_curiosity")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_laugh")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_curiosity")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_curiosity")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_laugh")
//                     {
//                         VisitIndex = 4
//                     }
//                 }),
//                 [AncientEventModel.CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_curiosity", "", "event:/sfx/npcs/tanx/tanx_laugh")
//                     {
//                         VisitIndex = 0
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar")
//                     {
//                         VisitIndex = 1
//                     },
//                     new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar", "", "event:/sfx/npcs/tanx/tanx_roar")
//                     {
//                         VisitIndex = 4
//                     }
//                 })
//             },
//             AgnosticDialogues = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[2]
//             {
//                 new AncientDialogue("event:/sfx/npcs/tanx/tanx_roar"),
//                 new AncientDialogue("event:/sfx/npcs/tanx/tanx_laugh")
//             })
//         };
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = BaseOptionPool.ToList();
//         if (Owner.Deck.Cards.Count((CardModel c) => ModelDb.Enchantment<Instinct>().CanEnchant(c)) >= 3)
//         {
//             list.Add(TriBoomerangOption);
//         }
//         return list.UnstableShuffle(Rng).Take(3).ToList();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_ancient::{count_enchantable, relic_options};

pub struct Tanx;

// DROPPED: dialogue sets, colours, audio, `AllPossibleOptions`.

/// `BaseOptionPool`
const BASE_OPTION_POOL: [RelicId; 9] = [
    RelicId::Claws,
    RelicId::Crossbow,
    RelicId::IronClub,
    RelicId::MeatCleaver,
    RelicId::Sai,
    RelicId::SpikedGauntlets,
    RelicId::TanxsWhistle,
    RelicId::ThrowingAxe,
    RelicId::WarHammer,
];
/// `_triBoomerangCount`
const TRI_BOOMERANG_COUNT: usize = 3;

impl EventBehavior for Tanx {
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let mut list: Vec<RelicId> = BASE_OPTION_POOL.to_vec();
        if count_enchantable(cx.g, event::owner(cx.g), EnchantmentId::Instinct) >= TRI_BOOMERANG_COUNT {
            list.push(RelicId::TriBoomerang);
        }
        event::with_rng(cx, |r| r.shuffle(&mut list));
        list.truncate(3);
        let options = relic_options(EventId::Tanx, &list);
        event::choose_ancient_relic(cx, me, &options)?;
        Ok(())
    }
}
