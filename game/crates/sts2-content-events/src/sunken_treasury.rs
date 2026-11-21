// PORT-STATUS: done
//! `SunkenTreasury` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SunkenTreasury.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SunkenTreasury : EventModel
// {
//     private const string _smallChestGoldKey = "SmallChestGold";
//     private const string _largeChestGoldKey = "LargeChestGold";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("SmallChestGold", 60m),
//         new DynamicVar("LargeChestGold", 333m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, FirstChest, "SUNKEN_TREASURY.pages.INITIAL.options.FIRST_CHEST"),
//             new EventOption(this, SecondChest, "SUNKEN_TREASURY.pages.INITIAL.options.SECOND_CHEST", HoverTipFactory.FromCardWithCardHoverTips<Greed>())
//         });
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars["SmallChestGold"].BaseValue += (decimal)(Rng.NextInt(16) - 8);
//         DynamicVars["LargeChestGold"].BaseValue += (decimal)(Rng.NextInt(61) - 30);
//     }
//     private async Task FirstChest()
//     {
//         await PlayerCmd.GainGold(DynamicVars["SmallChestGold"].BaseValue, Owner);
//         SetEventFinished(L10NLookup("SUNKEN_TREASURY.pages.FIRST_CHEST.description"));
//     }
//     private async Task SecondChest()
//     {
//         await PlayerCmd.GainGold(DynamicVars["LargeChestGold"].BaseValue, Owner);
//         await CardPileCmd.AddCurseToDeck<Greed>(Owner);
//         LocString locString = L10NLookup("SUNKEN_TREASURY.pages.SECOND_CHEST.description");
//         locString.Add("Monologue", new LocString("characters", Owner.Character.Id.Entry + ".goldMonologue"));
//         SetEventFinished(locString);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SunkenTreasury;

impl EventBehavior for SunkenTreasury {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "SmallChestGold", dec!(60));
        event::set_var(cx.g, "LargeChestGold", dec!(333));
        // CalculateVars
        let small = event::with_rng(cx, |r| r.next_int(16)) - 8;
        let v = event::var(cx.g, "SmallChestGold") + Dec::from_i32(small);
        event::set_var(cx.g, "SmallChestGold", v);
        let large = event::with_rng(cx, |r| r.next_int(61)) - 30;
        let v = event::var(cx.g, "LargeChestGold") + Dec::from_i32(large);
        event::set_var(cx.g, "LargeChestGold", v);
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options =
            [EventOption::new("SUNKEN_TREASURY.pages.INITIAL.options.FIRST_CHEST"), EventOption::new("SUNKEN_TREASURY.pages.INITIAL.options.SECOND_CHEST")];
        match event::choose_option(cx, PlayerId::SOLO, "SUNKEN_TREASURY.pages.INITIAL.description", &options)? {
            0 => {
                // FirstChest
                let gold = event::var(cx.g, "SmallChestGold");
                PlayerCmd::gain_gold(cx, PlayerId::SOLO, gold)?;
                event::finish(cx, "SUNKEN_TREASURY.pages.FIRST_CHEST.description")
            }
            _ => {
                // SecondChest
                let gold = event::var(cx.g, "LargeChestGold");
                PlayerCmd::gain_gold(cx, PlayerId::SOLO, gold)?;
                CardPileCmd::add_curse_to_deck(cx, PlayerId::SOLO, CardId::Greed)?;
                // locString.Add("Monologue", new LocString("characters", "<CHARACTER>.goldMonologue"))
                let monologue = format!("@characters:{}.goldMonologue", cx.players[0].character.slug());
                event::set_str_var(cx.g, "Monologue", monologue);
                event::finish(cx, "SUNKEN_TREASURY.pages.SECOND_CHEST.description")
            }
        }
    }
}
