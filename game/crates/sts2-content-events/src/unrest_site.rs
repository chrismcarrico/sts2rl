// PORT-STATUS: done
//! `UnrestSite` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/UnrestSite.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class UnrestSite : EventModel
// {
//     private const string _maxHpLossKey = "MaxHpLoss";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new HealVar(0m),
//         new DynamicVar("MaxHpLoss", 8m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => (decimal)p.Creature.CurrentHp <= (decimal)p.Creature.MaxHp * 0.70m);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Rest, "UNREST_SITE.pages.INITIAL.options.REST", HoverTipFactory.FromCardWithCardHoverTips<PoorSleep>()),
//             new EventOption(this, Kill, "UNREST_SITE.pages.INITIAL.options.KILL").ThatDecreasesMaxHp(DynamicVars["MaxHpLoss"].BaseValue)
//         });
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars.Heal.BaseValue = Owner.Creature.MaxHp - Owner.Creature.CurrentHp;
//     }
//     private async Task Rest()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//         await CardPileCmd.AddCursesToDeck(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(ModelDb.Card<PoorSleep>()), Owner);
//         SetEventFinished(L10NLookup("UNREST_SITE.pages.REST.description"));
//     }
//     private async Task Kill()
//     {
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["MaxHpLoss"].BaseValue, isFromCard: false);
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         SetEventFinished(L10NLookup("UNREST_SITE.pages.KILL.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnrestSite;

impl EventBehavior for UnrestSite {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Heal", dec!(0));
        event::set_var(cx.g, "MaxHpLoss", dec!(8));
        // CalculateVars
        let c = cx.creature(cx.player_creature());
        let heal = Dec::from_i32(c.max_hp - c.hp);
        event::set_var(cx.g, "Heal", heal);
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        let c = g.creature(CreatureId::PLAYER);
        Dec::from_i32(c.hp) <= Dec::from_i32(c.max_hp) * dec!(0.70)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("UNREST_SITE.pages.INITIAL.options.REST"), EventOption::new("UNREST_SITE.pages.INITIAL.options.KILL")];
        match event::choose_option(cx, PlayerId::SOLO, "UNREST_SITE.pages.INITIAL.description", &options)? {
            0 => {
                // Rest
                let heal = event::var(cx.g, "Heal");
                CreatureCmd::heal(cx, cx.player_creature(), heal)?;
                CardPileCmd::add_curses_to_deck(cx, PlayerId::SOLO, &[CardId::PoorSleep])?;
                event::finish(cx, "UNREST_SITE.pages.REST.description")
            }
            _ => {
                // Kill
                let loss = event::var(cx.g, "MaxHpLoss");
                CreatureCmd::lose_max_hp(cx, cx.player_creature(), loss, false)?;
                let relic = relic_bag::pull_next_relic_from_front(cx.g, PlayerId::SOLO);
                RelicCmd::obtain(cx, PlayerId::SOLO, relic)?;
                event::finish(cx, "UNREST_SITE.pages.KILL.description")
            }
        }
    }
}
