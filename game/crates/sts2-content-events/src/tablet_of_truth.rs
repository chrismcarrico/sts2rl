// PORT-STATUS: done
//! `TabletOfTruth` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TabletOfTruth.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TabletOfTruth : EventModel
// {
//     private const string _smashHpGainKey = "SmashHPGain";
//     private const string _decipherHpLossKey = "DecipherMaxHpLoss";
//     private int _decipherCount;
//     private int DecipherCount
//     {
//         get
//         {
//             return _decipherCount;
//         }
//         set
//         {
//             AssertMutable();
//             _decipherCount = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("SmashHPGain", 20m),
//         new DynamicVar("DecipherMaxHpLoss", 3m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Decipher, "TABLET_OF_TRUTH.pages.INITIAL.options.DECIPHER_1").ThatWillKillPlayerIf((Player p) => (decimal)p.Creature.MaxHp <= DynamicVars["DecipherMaxHpLoss"].BaseValue),
//             new EventOption(this, Smash, "TABLET_OF_TRUTH.pages.INITIAL.options.SMASH")
//         });
//     }
//     private async Task Smash()
//     {
//         Creature creature = Owner.Creature;
//         await CreatureCmd.Heal(creature, DynamicVars["SmashHPGain"].BaseValue);
//         SetEventFinished(L10NLookup("TABLET_OF_TRUTH.pages.SMASH.description"));
//     }
//     private async Task Decipher()
//     {
//         await LoseMaxHpAndUpgrade(DynamicVars["DecipherMaxHpLoss"].BaseValue);
//         DecipherCount++;
//         if (DecipherCount == 5)
//         {
//             SetEventFinished(L10NLookup($"TABLET_OF_TRUTH.pages.DECIPHER_{DecipherCount}.description"));
//             return;
//         }
//         DynamicVars["DecipherMaxHpLoss"].BaseValue = GetDecipherCost();
//         SetEventState(L10NLookup($"TABLET_OF_TRUTH.pages.DECIPHER_{DecipherCount}.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Decipher, $"TABLET_OF_TRUTH.pages.DECIPHER_{DecipherCount}.options.DECIPHER").ThatWillKillPlayerIf((Player p) => (decimal)p.Creature.MaxHp <= DynamicVars["DecipherMaxHpLoss"].BaseValue),
//             new EventOption(this, GiveUp, "TABLET_OF_TRUTH.pages.DECIPHER.options.GIVE_UP")
//         }));
//     }
//     public int GetDecipherCost()
//     {
//         Player owner = Owner;
//         switch (DecipherCount)
//         {
//         case 1:
//             return 6;
//         case 2:
//             return 12;
//         case 3:
//             return 24;
//         case 4:
//             return owner.Creature.MaxHp - 1;
//         default:
//             Log.Error($"DecipherCount: {DecipherCount} should not be called.");
//             return 999999999;
//         }
//     }
//     private Task GiveUp()
//     {
//         SetEventFinished(L10NLookup("TABLET_OF_TRUTH.pages.GIVE_UP.description"));
//         return Task.CompletedTask;
//     }
//     private async Task LoseMaxHpAndUpgrade(decimal hp)
//     {
//         if (!(hp < (decimal)Owner.Creature.MaxHp))
//         {
//             await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, Owner.Creature.MaxHp - 1, isFromCard: false);
//             await CreatureCmd.Kill(Owner.Creature);
//             return;
//         }
//         await CreatureCmd.LoseMaxHp(new ThrowingPlayerChoiceContext(), Owner.Creature, hp, isFromCard: false);
//         List<CardModel> list = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList();
//         if (_decipherCount == 4)
//         {
//             foreach (CardModel item in list)
//             {
//                 CardCmd.Upgrade(item, CardPreviewStyle.MessyLayout);
//                 await Cmd.CustomScaledWait(0.1f, 0.2f);
//             }
//             await Cmd.CustomScaledWait(0.6f, 1.2f);
//         }
//         else if (list.Count != 0)
//         {
//             CardModel card = Rng.NextItem(list);
//             CardCmd.Upgrade(card, CardPreviewStyle.EventLayout);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TabletOfTruth;

// `_decipherCount` is a local of `run` (the function replays from the event's start).
// DROPPED: `ThatWillKillPlayerIf` (a warning shown on the option).

/// `GetDecipherCost()`
fn get_decipher_cost(cx: &Cx, decipher_count: i32) -> i32 {
    let me = event::owner(cx.g);
    match decipher_count {
        1 => 6,
        2 => 12,
        3 => 24,
        4 => cx.creature(me.creature()).max_hp - 1,
        _ => 999999999,
    }
}

/// `LoseMaxHpAndUpgrade(hp)`
fn lose_max_hp_and_upgrade(cx: &mut Cx, hp: Dec, decipher_count: i32) -> R {
    let me = event::owner(cx.g);
    let creature = me.creature();
    let max_hp = cx.creature(creature).max_hp;
    if !(hp < Dec::from_i32(max_hp)) {
        CreatureCmd::lose_max_hp(cx, creature, Dec::from_i32(max_hp - 1), false)?;
        CreatureCmd::kill(cx, creature, false)?;
        return Ok(());
    }
    CreatureCmd::lose_max_hp(cx, creature, hp, false)?;
    let list: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
    if decipher_count == 4 {
        for item in list {
            CardCmd::upgrade(cx.g, item);
        }
    } else if !list.is_empty() {
        let card = event::with_rng(cx, |r| r.next_item(&list)).expect("non-empty");
        CardCmd::upgrade(cx.g, card);
    }
    Ok(())
}

impl EventBehavior for TabletOfTruth {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "SmashHPGain", dec!(20));
        event::set_var(cx.g, "DecipherMaxHpLoss", dec!(3));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut decipher_count = 0;
        let mut page = "TABLET_OF_TRUTH.pages.INITIAL.description".to_string();
        let mut options = [EventOption::new("TABLET_OF_TRUTH.pages.INITIAL.options.DECIPHER_1"), EventOption::new("TABLET_OF_TRUTH.pages.INITIAL.options.SMASH")];
        loop {
            if event::choose_option(cx, me, &page, &options)? != 0 {
                if decipher_count == 0 {
                    // Smash
                    let gain = event::var(cx.g, "SmashHPGain");
                    CreatureCmd::heal(cx, me.creature(), gain)?;
                    return event::finish(cx, "TABLET_OF_TRUTH.pages.SMASH.description");
                }
                // GiveUp
                return event::finish(cx, "TABLET_OF_TRUTH.pages.GIVE_UP.description");
            }
            // Decipher
            let loss = event::var(cx.g, "DecipherMaxHpLoss");
            lose_max_hp_and_upgrade(cx, loss, decipher_count)?;
            decipher_count += 1;
            if decipher_count == 5 {
                return event::finish(cx, "TABLET_OF_TRUTH.pages.DECIPHER_5.description");
            }
            let cost = get_decipher_cost(cx, decipher_count);
            event::set_var(cx.g, "DecipherMaxHpLoss", Dec::from_i32(cost));
            // The run is over once deciphering has killed the player: no further page is shown.
            if cx.is_dead(me.creature()) {
                return Ok(());
            }
            page = format!("TABLET_OF_TRUTH.pages.DECIPHER_{decipher_count}.description");
            options = [
                EventOption::new(format!("TABLET_OF_TRUTH.pages.DECIPHER_{decipher_count}.options.DECIPHER")),
                EventOption::new("TABLET_OF_TRUTH.pages.DECIPHER.options.GIVE_UP"),
            ];
        }
    }
}
