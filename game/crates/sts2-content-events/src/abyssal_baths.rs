// PORT-STATUS: done
//! `AbyssalBaths` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/AbyssalBaths.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class AbyssalBaths : EventModel
// {
//     private const int _baseDamage = 3;
//     private const int _damageScaling = 1;
//     private int _lingerCount;
//     private int LingerCount
//     {
//         get
//         {
//             return _lingerCount;
//         }
//         set
//         {
//             AssertMutable();
//             _lingerCount = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new MaxHpVar(2m),
//         new DamageVar(3m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new HealVar(10m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Immerse, "ABYSSAL_BATHS.pages.INITIAL.options.IMMERSE").ThatDoesDamage((decimal)DynamicVars.Damage.IntValue - DynamicVars.MaxHp.BaseValue),
//             new EventOption(this, Abstain, "ABYSSAL_BATHS.pages.INITIAL.options.ABSTAIN")
//         });
//     }
//     private async Task Immerse()
//     {
//         await OnImmerse();
//         SetEventState(L10NLookup("ABYSSAL_BATHS.pages.IMMERSE.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Linger, "ABYSSAL_BATHS.pages.ALL.options.LINGER").ThatDoesDamage((decimal)DynamicVars.Damage.IntValue - DynamicVars.MaxHp.BaseValue),
//             new EventOption(this, ExitBaths, "ABYSSAL_BATHS.pages.ALL.options.EXIT_BATHS")
//         }));
//     }
//     private async Task Abstain()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         SetEventFinished(L10NLookup("ABYSSAL_BATHS.pages.ABSTAIN.description"));
//     }
//     private async Task Linger()
//     {
//         LingerCount++;
//         if (LingerCount > 9)
//         {
//             LingerCount = 9;
//         }
//         await OnImmerse();
//         decimal damage = (decimal)DynamicVars.Damage.IntValue - DynamicVars.MaxHp.BaseValue;
//         if (WillKillPlayer(damage))
//         {
//             SetEventState(L10NLookup("ABYSSAL_BATHS.pages.DEATH_WARNING.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//             {
//                 new EventOption(this, Linger, "ABYSSAL_BATHS.pages.ALL.options.LINGER").ThatDoesDamage(damage),
//                 new EventOption(this, ExitBaths, "ABYSSAL_BATHS.pages.ALL.options.EXIT_BATHS")
//             }));
//             return;
//         }
//         SetEventState(L10NLookup($"ABYSSAL_BATHS.pages.LINGER{LingerCount}.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Linger, "ABYSSAL_BATHS.pages.ALL.options.LINGER").ThatDoesDamage(damage),
//             new EventOption(this, ExitBaths, "ABYSSAL_BATHS.pages.ALL.options.EXIT_BATHS")
//         }));
//     }
//     private bool WillKillPlayer(decimal damage)
//     {
//         return (decimal)Owner.Creature.CurrentHp <= damage;
//     }
//     private Task ExitBaths()
//     {
//         SetEventFinished(L10NLookup("ABYSSAL_BATHS.pages.EXIT_BATHS.description"));
//         return Task.CompletedTask;
//     }
//     private async Task OnImmerse()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Damage, null, null);
//         DynamicVars.Damage.BaseValue += 1m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AbyssalBaths;

/// `_lingerCount`
const LINGER_COUNT: usize = 0;

/// `OnImmerse()`
fn on_immerse(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    let max_hp = event::var(cx.g, "MaxHp");
    CreatureCmd::gain_max_hp(cx, me.creature(), max_hp)?;
    // `CreatureCmd.Damage(ctx, creature, DynamicVars.Damage, null, null)`: the DamageVar's value and props.
    let damage = event::var(cx.g, "Damage");
    CreatureCmd::damage_one(cx, me.creature(), damage, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
    event::set_var(cx.g, "Damage", damage + Dec::ONE);
    Ok(())
}

impl EventBehavior for AbyssalBaths {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "MaxHp", dec!(2));
        event::set_var(cx.g, "Damage", dec!(3));
        event::set_var(cx.g, "Heal", dec!(10));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("ABYSSAL_BATHS.pages.INITIAL.options.IMMERSE"),
            EventOption::new("ABYSSAL_BATHS.pages.INITIAL.options.ABSTAIN"),
        ];
        match event::choose_option(cx, me, "ABYSSAL_BATHS.pages.INITIAL.description", &options)? {
            0 => {
                // Immerse
                on_immerse(cx)?;
                let all = [
                    EventOption::new("ABYSSAL_BATHS.pages.ALL.options.LINGER"),
                    EventOption::new("ABYSSAL_BATHS.pages.ALL.options.EXIT_BATHS"),
                ];
                let mut page = "ABYSSAL_BATHS.pages.IMMERSE.description".to_string();
                loop {
                    // The run is over once the bath has killed the player: no further page is shown.
                    if cx.is_dead(me.creature()) {
                        return Ok(());
                    }
                    if event::choose_option(cx, me, &page, &all)? != 0 {
                        // ExitBaths
                        return event::finish(cx, "ABYSSAL_BATHS.pages.EXIT_BATHS.description");
                    }
                    // Linger
                    let st = event::state_mut(cx.g);
                    st.state[LINGER_COUNT] += 1;
                    if st.state[LINGER_COUNT] > 9 {
                        st.state[LINGER_COUNT] = 9;
                    }
                    let count = st.state[LINGER_COUNT];
                    on_immerse(cx)?;
                    let damage = Dec::from_i32(event::var_int(cx.g, "Damage")) - event::var(cx.g, "MaxHp");
                    // WillKillPlayer(damage)
                    page = if Dec::from_i32(cx.creature(me.creature()).hp) <= damage {
                        "ABYSSAL_BATHS.pages.DEATH_WARNING.description".to_string()
                    } else {
                        format!("ABYSSAL_BATHS.pages.LINGER{count}.description")
                    };
                }
            }
            _ => {
                // Abstain
                let heal = event::var_int(cx.g, "Heal");
                CreatureCmd::heal(cx, me.creature(), Dec::from_i32(heal))?;
                event::finish(cx, "ABYSSAL_BATHS.pages.ABSTAIN.description")
            }
        }
    }
}
