// PORT-STATUS: stub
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

pub struct RoomFullOfCheese;

impl EventBehavior for RoomFullOfCheese {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
