// PORT-STATUS: stub
//! `SpiralingWhirlpool` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SpiralingWhirlpool.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SpiralingWhirlpool : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(0m));
//     public override void CalculateVars()
//     {
//         DynamicVars.Heal.BaseValue = ((Owner != null) ? ((decimal)Owner.Creature.MaxHp * 0.33m) : 0m);
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Deck.Cards.Any(ModelDb.Enchantment<Spiral>().CanEnchant));
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, ObserveTheSpiral, "SPIRALING_WHIRLPOOL.pages.INITIAL.options.OBSERVE", HoverTipFactory.FromEnchantment<Spiral>()),
//             new EventOption(this, Drink, "SPIRALING_WHIRLPOOL.pages.INITIAL.options.DRINK")
//         });
//     }
//     private async Task ObserveTheSpiral()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForEnchantment(Owner, ModelDb.Enchantment<Spiral>(), 1, (CardModel? c) => ModelDb.Enchantment<Spiral>().CanEnchant(c), new CardSelectorPrefs(CardSelectorPrefs.EnchantSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             CardCmd.Enchant<Spiral>(cardModel, 1m);
//             NCardEnchantVfx nCardEnchantVfx = NCardEnchantVfx.Create(cardModel);
//             if (nCardEnchantVfx != null)
//             {
//                 NRun.Instance?.GlobalUi.CardPreviewContainer.AddChildSafely(nCardEnchantVfx);
//             }
//         }
//         SetEventFinished(L10NLookup("SPIRALING_WHIRLPOOL.pages.OBSERVE.description"));
//     }
//     private async Task Drink()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         SetEventFinished(L10NLookup("SPIRALING_WHIRLPOOL.pages.DRINK.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpiralingWhirlpool;

impl EventBehavior for SpiralingWhirlpool {
    fn ported(&self) -> bool {
        false
    }
    fn run(&self, cx: &mut Cx) -> R {
        event::finish(cx, "UNPORTED")
    }
}
