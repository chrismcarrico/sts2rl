// PORT-STATUS: done
//! `TrashHeap` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TrashHeap.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TrashHeap : EventModel
// {
//     private static RelicModel[] Relics => new RelicModel[5]
//     {
//         ModelDb.Relic<DarkstonePeriapt>(),
//         ModelDb.Relic<DreamCatcher>(),
//         ModelDb.Relic<HandDrill>(),
//         ModelDb.Relic<MawBank>(),
//         ModelDb.Relic<TheBoot>()
//     };
//     private static CardModel[] Cards => new CardModel[10]
//     {
//         ModelDb.Card<Caltrops>(),
//         ModelDb.Card<Clash>(),
//         ModelDb.Card<Distraction>(),
//         ModelDb.Card<DualWield>(),
//         ModelDb.Card<Entrench>(),
//         ModelDb.Card<HelloWorld>(),
//         ModelDb.Card<Outmaneuver>(),
//         ModelDb.Card<Rebound>(),
//         ModelDb.Card<RipAndTear>(),
//         ModelDb.Card<Stack>()
//     };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HpLossVar(8m),
//         new GoldVar(100)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player player) => player.Creature.CurrentHp > 5);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, DiveIn, "TRASH_HEAP.pages.INITIAL.options.DIVE_IN").ThatDoesDamage(DynamicVars.HpLoss.IntValue),
//             new EventOption(this, Grab, "TRASH_HEAP.pages.INITIAL.options.GRAB")
//         });
//     }
//     private async Task DiveIn()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.IntValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         RelicModel relicModel = Rng.NextItem(Relics);
//         await RelicCmd.Obtain(relicModel.ToMutable(), Owner);
//         SetEventFinished(L10NLookup("TRASH_HEAP.pages.DIVE_IN.description"));
//     }
//     private async Task Grab()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         CardModel card = Owner.RunState.CreateCard(Rng.NextItem(Cards), Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(L10NLookup("TRASH_HEAP.pages.GRAB.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct TrashHeap;

/// `Relics`
const RELICS: [RelicId; 5] = [RelicId::DarkstonePeriapt, RelicId::DreamCatcher, RelicId::HandDrill, RelicId::MawBank, RelicId::TheBoot];

/// `Cards`
const CARDS: [CardId; 10] = [
    CardId::Caltrops,
    CardId::Clash,
    CardId::Distraction,
    CardId::DualWield,
    CardId::Entrench,
    CardId::HelloWorld,
    CardId::Outmaneuver,
    CardId::Rebound,
    CardId::RipAndTear,
    CardId::Stack,
];

impl EventBehavior for TrashHeap {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "HpLoss", dec!(8));
        event::set_var(cx.g, "Gold", dec!(100));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(player => player.Creature.CurrentHp > 5)`
        g.player_ids().all(|p| g.creature(p.creature()).hp > 5)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [EventOption::new("TRASH_HEAP.pages.INITIAL.options.DIVE_IN"), EventOption::new("TRASH_HEAP.pages.INITIAL.options.GRAB")];
        match event::choose_option(cx, me, "TRASH_HEAP.pages.INITIAL.description", &options)? {
            0 => {
                // DiveIn
                let loss = event::var_int(cx.g, "HpLoss");
                hp_loss(cx, Dec::from_i32(loss))?;
                let relic_model = event::with_rng(cx, |r| r.next_item(&RELICS)).expect("relics");
                RelicCmd::obtain(cx, me, relic_model)?;
                event::finish(cx, "TRASH_HEAP.pages.DIVE_IN.description")
            }
            _ => {
                // Grab
                let gold = event::var(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                let id = event::with_rng(cx, |r| r.next_item(&CARDS)).expect("cards");
                let card = run::create_card(cx.g, me, id);
                CardPileCmd::add_to(cx, card, PileType::Deck)?;
                event::finish(cx, "TRASH_HEAP.pages.GRAB.description")
            }
        }
    }
}
