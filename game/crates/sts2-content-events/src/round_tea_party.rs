// PORT-STATUS: done
//! `RoundTeaParty` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/RoundTeaParty.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class RoundTeaParty : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(11m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new StringVar("Relic", ModelDb.Relic<RoyalPoison>().Title.GetFormattedText())
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Creature.CurrentHp >= 12);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, EnjoyTea, "ROUND_TEA_PARTY.pages.INITIAL.options.ENJOY_TEA", HoverTipFactory.FromRelic<RoyalPoison>()),
//             new EventOption(this, PickFight, "ROUND_TEA_PARTY.pages.INITIAL.options.PICK_FIGHT").ThatDoesDamage(DynamicVars.Damage.BaseValue)
//         });
//     }
//     private async Task EnjoyTea()
//     {
//         Creature targetCreature = Owner.Creature;
//         await RelicCmd.Obtain<RoyalPoison>(Owner);
//         await CreatureCmd.Heal(targetCreature, targetCreature.MaxHp - targetCreature.CurrentHp);
//         SetEventFinished(L10NLookup("ROUND_TEA_PARTY.pages.ENJOY_TEA.description"));
//     }
//     private Task PickFight()
//     {
//         SetEventState(L10NLookup("ROUND_TEA_PARTY.pages.PICK_FIGHT.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, ContinueFight, "ROUND_TEA_PARTY.pages.PICK_FIGHT.options.CONTINUE_FIGHT").ThatWontSaveToChoiceHistory()));
//         return Task.CompletedTask;
//     }
//     private async Task ContinueFight()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//         await RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner).ToMutable(), Owner);
//         SetEventFinished(L10NLookup("ROUND_TEA_PARTY.pages.CONTINUE_FIGHT.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct RoundTeaParty;

impl EventBehavior for RoundTeaParty {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Damage", dec!(11));
        event::set_str_var(cx.g, "Relic", RelicId::RoyalPoison.title());
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Creature.CurrentHp >= 12)`
        g.player_ids().all(|p| g.creature(p.creature()).hp >= 12)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("ROUND_TEA_PARTY.pages.INITIAL.options.ENJOY_TEA"), EventOption::new("ROUND_TEA_PARTY.pages.INITIAL.options.PICK_FIGHT")];
        match event::choose_option(cx, me, "ROUND_TEA_PARTY.pages.INITIAL.description", &options)? {
            0 => {
                // EnjoyTea
                let target_creature = me.creature();
                RelicCmd::obtain(cx, me, RelicId::RoyalPoison)?;
                let c = cx.creature(target_creature);
                let amount = Dec::from_i32(c.max_hp - c.hp);
                CreatureCmd::heal(cx, target_creature, amount)?;
                event::finish(cx, "ROUND_TEA_PARTY.pages.ENJOY_TEA.description")
            }
            _ => {
                // PickFight
                let options = [EventOption::new("ROUND_TEA_PARTY.pages.PICK_FIGHT.options.CONTINUE_FIGHT")];
                event::choose_option(cx, me, "ROUND_TEA_PARTY.pages.PICK_FIGHT.description", &options)?;
                // ContinueFight
                let damage = event::var(cx.g, "Damage");
                hp_loss(cx, damage)?;
                let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                RelicCmd::obtain(cx, me, relic)?;
                event::finish(cx, "ROUND_TEA_PARTY.pages.CONTINUE_FIGHT.description")
            }
        }
    }
}
