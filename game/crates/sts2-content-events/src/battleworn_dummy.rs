// PORT-STATUS: done
//! `BattlewornDummy` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/BattlewornDummy.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class BattlewornDummy : EventModel
// {
//     private const string _setting1HpKey = "Setting1Hp";
//     private const string _setting2HpKey = "Setting2Hp";
//     private const string _setting3HpKey = "Setting3Hp";
//     public override bool IsShared => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DynamicVar("Setting1Hp", ModelDb.Monster<BattleFriendV1>().MinInitialHp),
//         new DynamicVar("Setting2Hp", ModelDb.Monster<BattleFriendV2>().MinInitialHp),
//         new DynamicVar("Setting3Hp", ModelDb.Monster<BattleFriendV3>().MinInitialHp)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         int playerCount = Owner?.RunState.Players.Count ?? 1;
//         int actIndex = Owner?.RunState.CurrentActIndex ?? 0;
//         DynamicVars["Setting1Hp"].BaseValue = Creature.ScaleHpForMultiplayer(ModelDb.Monster<BattleFriendV1>().MinInitialHp, ModelDb.Encounter<BattlewornDummyEventEncounter>(), playerCount, actIndex);
//         DynamicVars["Setting2Hp"].BaseValue = Creature.ScaleHpForMultiplayer(ModelDb.Monster<BattleFriendV2>().MinInitialHp, ModelDb.Encounter<BattlewornDummyEventEncounter>(), playerCount, actIndex);
//         DynamicVars["Setting3Hp"].BaseValue = Creature.ScaleHpForMultiplayer(ModelDb.Monster<BattleFriendV3>().MinInitialHp, ModelDb.Encounter<BattlewornDummyEventEncounter>(), playerCount, actIndex);
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             new EventOption(this, Setting1, "BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_1"),
//             new EventOption(this, Setting2, "BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_2"),
//             new EventOption(this, Setting3, "BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_3")
//         });
//     }
//     private Task Setting1()
//     {
//         StartCombat(BattlewornDummyEventEncounter.DummySetting.Setting1);
//         return Task.CompletedTask;
//     }
//     private Task Setting2()
//     {
//         StartCombat(BattlewornDummyEventEncounter.DummySetting.Setting2);
//         return Task.CompletedTask;
//     }
//     private Task Setting3()
//     {
//         StartCombat(BattlewornDummyEventEncounter.DummySetting.Setting3);
//         return Task.CompletedTask;
//     }
//     public override async Task Resume(AbstractRoom room)
//     {
//         CombatRoom combatRoom = (CombatRoom)room;
//         BattlewornDummyEventEncounter battlewornDummyEventEncounter = (BattlewornDummyEventEncounter)combatRoom.Encounter;
//         if (battlewornDummyEventEncounter.RanOutOfTime)
//         {
//             SetEventFinished(L10NLookup("BATTLEWORN_DUMMY.pages.DEFEAT.description"));
//             return;
//         }
//         SetEventFinished(L10NLookup("BATTLEWORN_DUMMY.pages.VICTORY.description"));
//         switch (battlewornDummyEventEncounter.Setting)
//         {
//         case BattlewornDummyEventEncounter.DummySetting.Setting1:
//         {
//             IEnumerable<PotionModel> items = Owner.Character.PotionPool.GetUnlockedPotions(Owner.UnlockState).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(Owner.UnlockState));
//             PotionModel potionModel = Owner.PlayerRng.Rewards.NextItem(items);
//             if (potionModel != null)
//             {
//                 await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//                 {
//                     new PotionReward(potionModel.ToMutable(), Owner)
//                 });
//             }
//             break;
//         }
//         case BattlewornDummyEventEncounter.DummySetting.Setting2:
//         {
//             IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c?.IsUpgradable ?? false).ToList().StableShuffle(Rng)
//                 .Take(2);
//             {
//                 foreach (CardModel item in enumerable)
//                 {
//                     CardCmd.Upgrade(item);
//                 }
//                 break;
//             }
//         }
//         case BattlewornDummyEventEncounter.DummySetting.Setting3:
//         {
//             RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//             await RelicCmd.Obtain(relic, Owner);
//             break;
//         }
//         default:
//             throw new InvalidOperationException("Setting must be set!");
//         }
//     }
//     private void StartCombat(BattlewornDummyEventEncounter.DummySetting setting)
//     {
//         BattlewornDummyEventEncounter battlewornDummyEventEncounter = (BattlewornDummyEventEncounter)ModelDb.Encounter<BattlewornDummyEventEncounter>().ToMutable();
//         battlewornDummyEventEncounter.Setting = setting;
//         EnterCombatWithoutExitingEvent(battlewornDummyEventEncounter, Array.Empty<Reward>(), shouldResumeAfterCombat: true);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_a::upgrade_random_deck_cards;

pub struct BattlewornDummy;

/// `BattlewornDummyEventEncounter.Setting` (slot of the encounter's state; `DummySetting` 1..=3).
const ENC_SETTING: usize = 0;
/// `BattlewornDummyEventEncounter.RanOutOfTime`
const ENC_RAN_OUT_OF_TIME: usize = 1;

/// The `SettingNHp` vars: the dummies' `MinInitialHp`, scaled for the party when `scale`. Only
/// shown in the option text.
fn set_hp_vars(cx: &mut Cx, scale: bool) {
    for (key, m) in [("Setting1Hp", MonsterId::BattleFriendV1), ("Setting2Hp", MonsterId::BattleFriendV2), ("Setting3Hp", MonsterId::BattleFriendV3)] {
        let mut hp = Dec::from_i32(cx.g.asc(m.def().min_hp));
        if scale {
            // MP: `int playerCount = Owner?.RunState.Players.Count ?? 1` (the engine helper reads the run's player count)
            // MP: `Setting1Hp = Creature.ScaleHpForMultiplayer(BattleFriendV1.MinInitialHp, ..)`
            // MP: `Setting2Hp = Creature.ScaleHpForMultiplayer(BattleFriendV2.MinInitialHp, ..)`
            // MP: `Setting3Hp = Creature.ScaleHpForMultiplayer(BattleFriendV3.MinInitialHp, ..)`
            hp = combat::scale_hp_for_multiplayer(cx.g, hp, Some(EncounterId::BattlewornDummyEventEncounter));
        }
        event::set_var(cx.g, key, hp);
    }
}

impl EventBehavior for BattlewornDummy {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        // CanonicalVars: the unscaled `MinInitialHp`.
        set_hp_vars(cx, false);
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // MP: `IsShared => true`: the party fights one dummy; the event's logic runs for its owner.
        // GenerateInitialOptions
        set_hp_vars(cx, true);
        let options = [
            EventOption::new("BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_1"),
            EventOption::new("BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_2"),
            EventOption::new("BATTLEWORN_DUMMY.pages.INITIAL.options.SETTING_3"),
        ];
        let pick = event::choose_option(cx, me, "BATTLEWORN_DUMMY.pages.INITIAL.description", &options)?;
        // StartCombat(setting)
        let mut state = [0; 4];
        state[ENC_SETTING] = pick as i32 + 1;
        event::enter_combat_with(cx, EncounterId::BattlewornDummyEventEncounter, Some(state), Vec::new(), true)
    }

    fn resume(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let enc = cx.run().last_encounter_state;
        if enc[ENC_RAN_OUT_OF_TIME] != 0 {
            return event::finish(cx, "BATTLEWORN_DUMMY.pages.DEFEAT.description");
        }
        event::finish(cx, "BATTLEWORN_DUMMY.pages.VICTORY.description")?;
        match enc[ENC_SETTING] {
            1 => {
                // Character potion pool, then the shared pool.
                let items = relic_bag::potion_options(cx.g, me, &[]);
                let potion_model = cx.player_rng(me, PStream::Rewards).next_item(&items);
                if let Some(p) = potion_model {
                    rewards::offer_custom(cx, me, vec![Reward::potion(p)])?;
                }
            }
            2 => upgrade_random_deck_cards(cx, 2),
            3 => {
                let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                RelicCmd::obtain(cx, me, relic)?;
            }
            _ => panic!("Setting must be set!"),
        }
        Ok(())
    }
}
