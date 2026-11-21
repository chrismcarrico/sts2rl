// PORT-STATUS: done
//! `RoomFullOfCheese` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/RoomFullOfCheese.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class RoomFullOfCheese : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(14m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.CurrentActIndex < 2;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Gorge, "ROOM_FULL_OF_CHEESE.pages.INITIAL.options.GORGE"),
//             new EventOption(this, Search, "ROOM_FULL_OF_CHEESE.pages.INITIAL.options.SEARCH", HoverTipFactory.FromRelic<ChosenCheese>()).ThatDoesDamage(DynamicVars.Damage.BaseValue)
//         });
//     }
//     private async Task Gorge()
//     {
//         Player owner = Owner;
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithUniformOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(owner.Character.CardPool), (CardModel c) => c.Rarity == CardRarity.Common).WithFlags(CardCreationFlags.NoRarityModification);
//         List<CardCreationResult> cards = CardFactory.CreateForReward(owner, 8, options).ToList();
//         foreach (CardModel item in await CardSelectCmd.FromSimpleGridForRewards(prefs: new CardSelectorPrefs(L10NLookup("ROOM_FULL_OF_CHEESE.pages.GORGE.selectionScreenPrompt"), 2), context: new BlockingPlayerChoiceContext(), cards: cards, player: owner))
//         {
//             CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(item, PileType.Deck));
//         }
//         SetEventFinished(L10NLookup("ROOM_FULL_OF_CHEESE.pages.GORGE.description"));
//     }
//     private async Task Search()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//         await RelicCmd.Obtain<ChosenCheese>(Owner);
//         SetEventFinished(L10NLookup("ROOM_FULL_OF_CHEESE.pages.SEARCH.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct RoomFullOfCheese;

impl EventBehavior for RoomFullOfCheese {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Damage", dec!(14));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        g.act_index < 2
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options =
            [EventOption::new("ROOM_FULL_OF_CHEESE.pages.INITIAL.options.GORGE"), EventOption::new("ROOM_FULL_OF_CHEESE.pages.INITIAL.options.SEARCH")];
        match event::choose_option(cx, PlayerId::SOLO, "ROOM_FULL_OF_CHEESE.pages.INITIAL.description", &options)? {
            0 => {
                // Gorge
                let pool = cx.players[0].character.def().card_pool.expect("character has a card pool");
                let options = CardCreationOptions::for_non_combat_with_uniform_odds(vec![pool], CardFilter::Rarity(CardRarity::Common))
                    .with_flags(CardCreationFlags::NO_RARITY_MODIFICATION);
                let cards = rewards::create_for_reward(cx, PlayerId::SOLO, 8, &options)?;
                // prompt: `ROOM_FULL_OF_CHEESE.pages.GORGE.selectionScreenPrompt`
                let selected = CardSelectCmd::from_simple_grid_for_rewards(cx, PlayerId::SOLO, &cards, Prefs::source(2))?;
                for item in selected {
                    CardPileCmd::add_to(cx, item, PileType::Deck)?;
                }
                event::finish(cx, "ROOM_FULL_OF_CHEESE.pages.GORGE.description")
            }
            _ => {
                // Search
                let damage = event::var(cx.g, "Damage");
                hp_loss(cx, damage)?;
                RelicCmd::obtain(cx, PlayerId::SOLO, RelicId::ChosenCheese)?;
                event::finish(cx, "ROOM_FULL_OF_CHEESE.pages.SEARCH.description")
            }
        }
    }
}
