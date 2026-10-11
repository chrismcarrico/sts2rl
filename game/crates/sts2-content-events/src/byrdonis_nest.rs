// PORT-STATUS: stub
//! `ByrdonisNest` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ByrdonisNest.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ByrdonisNest : EventModel
// {
//     private const string _cardKey = "Card";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new MaxHpVar(7m),
//         new StringVar("Card", ModelDb.Card<ByrdonisEgg>().Title)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Eat, "BYRDONIS_NEST.pages.INITIAL.options.EAT"),
//             new EventOption(this, Take, "BYRDONIS_NEST.pages.INITIAL.options.TAKE", HoverTipFactory.FromCardWithCardHoverTips<ByrdonisEgg>())
//         });
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => !p.HasEventPet());
//     }
//     private async Task Eat()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         SetEventFinished(L10NLookup("BYRDONIS_NEST.pages.EAT.description"));
//     }
//     private async Task Take()
//     {
//         CardModel card = Owner.RunState.CreateCard<ByrdonisEgg>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 2f);
//         SetEventFinished(L10NLookup("BYRDONIS_NEST.pages.TAKE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ByrdonisNest;

impl EventBehavior for ByrdonisNest {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
