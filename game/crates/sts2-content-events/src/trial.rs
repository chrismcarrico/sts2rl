// PORT-STATUS: done
//! `Trial` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/Trial.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class Trial : EventModel
// {
//     private static readonly string _trialMerchantVfx = SceneHelper.GetScenePath("vfx/events/trial_merchant_vfx");
//     private static readonly string _trialNobleVfx = SceneHelper.GetScenePath("vfx/events/trial_noble_vfx");
//     private static readonly string _trialNondescriptVfx = SceneHelper.GetScenePath("vfx/events/trial_nondescript_vfx");
//     private const string _entrantNumberKey = "EntrantNumber";
//     private const string _trialResultKey = "TrialResult";
//     private const string _trialStoryKey = "TrialStory";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("EntrantNumber", -1m));
//     private static string TrialStartedPath => ImageHelper.GetImagePath("events/trial_started.png");
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Accept, "TRIAL.pages.INITIAL.options.ACCEPT"),
//             new EventOption(this, Reject, "TRIAL.pages.INITIAL.options.REJECT")
//         });
//     }
//     public override IEnumerable<string> GetAssetPaths(IRunState runState)
//     {
//         List<string> list = new List<string>();
//         list.AddRange(base.GetAssetPaths(runState));
//         list.Add(TrialStartedPath);
//         list.Add(_trialMerchantVfx);
//         list.Add(_trialNobleVfx);
//         list.Add(_trialNondescriptVfx);
//         return new _003C_003Ez__ReadOnlyList<string>(list);
//     }
//     private Task Accept()
//     {
//         if (LocalContext.IsMe(Owner))
//         {
//             NEventRoom.Instance.Layout.RemoveNodesOnPortrait();
//         }
//         string portraitPath;
//         string entryName;
//         EventOption[] eventOptions;
//         switch (Rng.NextInt(3))
//         {
//         case 0:
//             portraitPath = _trialMerchantVfx;
//             entryName = "TRIAL.pages.MERCHANT.description";
//             eventOptions = new EventOption[2]
//             {
//                 new EventOption(this, MerchantGuilty, "TRIAL.pages.MERCHANT.options.GUILTY", HoverTipFactory.FromCardWithCardHoverTips<Regret>()),
//                 new EventOption(this, MerchantInnocent, "TRIAL.pages.MERCHANT.options.INNOCENT", HoverTipFactory.FromCardWithCardHoverTips<Shame>())
//             };
//             break;
//         case 1:
//             portraitPath = _trialNobleVfx;
//             entryName = "TRIAL.pages.NOBLE.description";
//             eventOptions = new EventOption[2]
//             {
//                 new EventOption(this, NobleGuilty, "TRIAL.pages.NOBLE.options.GUILTY"),
//                 new EventOption(this, NobleInnocent, "TRIAL.pages.NOBLE.options.INNOCENT", HoverTipFactory.FromCardWithCardHoverTips<Regret>())
//             };
//             break;
//         case 2:
//             portraitPath = _trialNondescriptVfx;
//             entryName = "TRIAL.pages.NONDESCRIPT.description";
//             eventOptions = new EventOption[2]
//             {
//                 new EventOption(this, NondescriptGuilty, "TRIAL.pages.NONDESCRIPT.options.GUILTY", HoverTipFactory.FromCardWithCardHoverTips<Doubt>()),
//                 new EventOption(this, NondescriptInnocent, "TRIAL.pages.NONDESCRIPT.options.INNOCENT", HoverTipFactory.FromCardWithCardHoverTips<Doubt>().Concat(new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform))))
//             };
//             break;
//         default:
//             throw new ArgumentOutOfRangeException();
//         }
//         AddVfxAnchoredToPortrait(portraitPath);
//         if (LocalContext.IsMe(Owner))
//         {
//             NEventRoom.Instance.SetPortrait(PreloadManager.Cache.GetTexture2D(TrialStartedPath));
//         }
//         LocString locString = L10NLookup("TRIAL.trialFormat");
//         locString.Add(new StringVar("TrialStory", L10NLookup(entryName).GetRawText()));
//         SetEventState(locString, eventOptions);
//         return Task.CompletedTask;
//     }
//     private Task Reject()
//     {
//         EventOption[] eventOptions = new EventOption[2]
//         {
//             new EventOption(this, Accept, "TRIAL.pages.REJECT.options.ACCEPT"),
//             new EventOption(this, DoubleDown, "TRIAL.pages.REJECT.options.DOUBLE_DOWN", false, true).ThatWillKillPlayerIf((Player _) => true)
//         };
//         LocString description = L10NLookup("TRIAL.pages.REJECT.description");
//         SetEventState(description, eventOptions);
//         return Task.CompletedTask;
//     }
//     private Task DoubleDown()
//     {
//         NModalContainer.Instance.Add(NAbandonRunConfirmPopup.Create(null));
//         return Task.CompletedTask;
//     }
//     private void AddVfxAnchoredToPortrait(string portraitPath)
//     {
//         if (LocalContext.IsMe(Owner))
//         {
//             Node2D node2D = PreloadManager.Cache.GetScene(portraitPath).Instantiate<Node2D>(PackedScene.GenEditState.Disabled);
//             node2D.Position = new Vector2(292f, 68f);
//             NEventRoom.Instance.Layout.AddVfxAnchoredToPortrait(node2D);
//         }
//     }
//     private async Task MerchantGuilty()
//     {
//         await CardPileCmd.AddCurseToDeck<Regret>(Owner);
//         for (int i = 0; i < 2; i++)
//         {
//             await RelicCmd.Obtain(RelicFactory.PullNextRelicFromFront(Owner).ToMutable(), Owner);
//         }
//         SetTrialFinished("TRIAL.pages.MERCHANT_GUILTY.description");
//     }
//     private async Task MerchantInnocent()
//     {
//         await CardPileCmd.AddCurseToDeck<Shame>(Owner);
//         foreach (CardModel item in await CardSelectCmd.FromDeckForUpgrade(prefs: new CardSelectorPrefs(CardSelectorPrefs.UpgradeSelectionPrompt, 2), player: Owner))
//         {
//             CardCmd.Upgrade(item);
//         }
//         SetTrialFinished("TRIAL.pages.MERCHANT_INNOCENT.description");
//     }
//     private async Task NobleGuilty()
//     {
//         await CreatureCmd.Heal(Owner.Creature, 10m);
//         SetTrialFinished("TRIAL.pages.NOBLE_GUILTY.description");
//     }
//     private async Task NobleInnocent()
//     {
//         await CardPileCmd.AddCurseToDeck<Regret>(Owner);
//         await PlayerCmd.GainGold(300m, Owner);
//         SetTrialFinished("TRIAL.pages.NOBLE_INNOCENT.description");
//     }
//     private async Task NondescriptGuilty()
//     {
//         await CardPileCmd.AddCurseToDeck<Doubt>(Owner);
//         List<Reward> list = new List<Reward>();
//         for (int i = 0; i < 2; i++)
//         {
//             list.Add(new CardReward(CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(Owner.Character.CardPool)), 3, Owner));
//         }
//         await RewardsCmd.OfferCustom(Owner, list);
//         SetTrialFinished("TRIAL.pages.NONDESCRIPT_GUILTY.description");
//     }
//     private async Task NondescriptInnocent()
//     {
//         await CardPileCmd.AddCurseToDeck<Doubt>(Owner);
//         List<CardModel> list = (await CardSelectCmd.FromDeckForTransformation(prefs: new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 2), player: Owner)).ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.TransformToRandom(item, Rng, CardPreviewStyle.EventLayout);
//         }
//         SetTrialFinished("TRIAL.pages.NONDESCRIPT_INNOCENT.description");
//     }
//     private void SetTrialFinished(string trialResultLoc)
//     {
//         LocString locString = L10NLookup("TRIAL.trialResult");
//         locString.Add(new StringVar("TrialResult", L10NLookup(trialResultLoc).GetRawText()));
//         SetEventFinished(locString);
//     }
//     public override void CalculateVars()
//     {
//         if (DynamicVars["EntrantNumber"].BaseValue == -1m)
//         {
//             DynamicVars["EntrantNumber"].BaseValue = MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextInt(101, 999);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Trial;

// DROPPED: portrait VFX (`AddVfxAnchoredToPortrait`, `SetPortrait`, `RemoveNodesOnPortrait`), asset paths.
// The trial pages are shown under their own keys (`TRIAL.pages.<CASE>.description` and
// `TRIAL.pages.<CASE>_<VERDICT>.description`) rather than `TRIAL.trialFormat` / `TRIAL.trialResult`; the
// `TrialStory` / `TrialResult` string vars name those entries for a front end that wraps them.
// DROPPED: `CalculateVars` rolls `EntrantNumber` with `Rng.Chaotic` (display only); the var keeps its
// canonical -1.

/// `SetTrialFinished(trialResultLoc)`
fn set_trial_finished(cx: &mut Cx, trial_result_loc: &str) -> R {
    // `locString.Add(new StringVar("TrialResult", L10NLookup(trialResultLoc).GetRawText()))` (display only)
    event::set_str_var(cx.g, "TrialResult", format!("@events:{trial_result_loc}"));
    event::finish(cx, trial_result_loc)
}

impl Trial {
    /// `Accept()` and the verdict handlers it leads to.
    fn accept(cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        match event::with_rng(cx, |r| r.next_int(3)) {
            0 => {
                let options = [EventOption::new("TRIAL.pages.MERCHANT.options.GUILTY"), EventOption::new("TRIAL.pages.MERCHANT.options.INNOCENT")];
                event::set_str_var(cx.g, "TrialStory", "@events:TRIAL.pages.MERCHANT.description");
                match event::choose_option(cx, me, "TRIAL.pages.MERCHANT.description", &options)? {
                    0 => {
                        // MerchantGuilty
                        CardPileCmd::add_curse_to_deck(cx, me, CardId::Regret)?;
                        for _ in 0..2 {
                            let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
                            RelicCmd::obtain(cx, me, relic)?;
                        }
                        set_trial_finished(cx, "TRIAL.pages.MERCHANT_GUILTY.description")
                    }
                    _ => {
                        // MerchantInnocent
                        CardPileCmd::add_curse_to_deck(cx, me, CardId::Shame)?;
                        for item in CardSelectCmd::from_deck_for_upgrade(cx, me, Prefs::upgrade(2))? {
                            CardCmd::upgrade(cx.g, item);
                        }
                        set_trial_finished(cx, "TRIAL.pages.MERCHANT_INNOCENT.description")
                    }
                }
            }
            1 => {
                let options = [EventOption::new("TRIAL.pages.NOBLE.options.GUILTY"), EventOption::new("TRIAL.pages.NOBLE.options.INNOCENT")];
                event::set_str_var(cx.g, "TrialStory", "@events:TRIAL.pages.NOBLE.description");
                match event::choose_option(cx, me, "TRIAL.pages.NOBLE.description", &options)? {
                    0 => {
                        // NobleGuilty
                        CreatureCmd::heal(cx, me.creature(), dec!(10))?;
                        set_trial_finished(cx, "TRIAL.pages.NOBLE_GUILTY.description")
                    }
                    _ => {
                        // NobleInnocent
                        CardPileCmd::add_curse_to_deck(cx, me, CardId::Regret)?;
                        PlayerCmd::gain_gold(cx, me, dec!(300))?;
                        set_trial_finished(cx, "TRIAL.pages.NOBLE_INNOCENT.description")
                    }
                }
            }
            2 => {
                let options =
                    [EventOption::new("TRIAL.pages.NONDESCRIPT.options.GUILTY"), EventOption::new("TRIAL.pages.NONDESCRIPT.options.INNOCENT")];
                event::set_str_var(cx.g, "TrialStory", "@events:TRIAL.pages.NONDESCRIPT.description");
                match event::choose_option(cx, me, "TRIAL.pages.NONDESCRIPT.description", &options)? {
                    0 => {
                        // NondescriptGuilty
                        CardPileCmd::add_curse_to_deck(cx, me, CardId::Doubt)?;
                        let pool = cx.player(me).character.def().card_pool.expect("card pool");
                        let mut list = Vec::new();
                        for _ in 0..2 {
                            list.push(Reward::cards(CardCreationOptions::for_non_combat_with_default_odds(vec![pool], CardFilter::None), 3));
                        }
                        rewards::offer_custom(cx, me, list)?;
                        set_trial_finished(cx, "TRIAL.pages.NONDESCRIPT_GUILTY.description")
                    }
                    _ => {
                        // NondescriptInnocent
                        CardPileCmd::add_curse_to_deck(cx, me, CardId::Doubt)?;
                        let list = CardSelectCmd::from_deck_for_transformation(cx, me, Prefs::transform(2))?;
                        for item in list {
                            CardCmd::transform_to_random(cx, item, RngSel::Event)?;
                        }
                        set_trial_finished(cx, "TRIAL.pages.NONDESCRIPT_INNOCENT.description")
                    }
                }
            }
            _ => panic!("ArgumentOutOfRangeException"),
        }
    }
}

impl EventBehavior for Trial {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "EntrantNumber", dec!(-1));
        Ok(())
    }

    // MP-OK: `LocalContext.IsMe(Owner)` before `RemoveNodesOnPortrait()`: portrait nodes only.
    // MP-OK: `LocalContext.IsMe(Owner)` before `SetPortrait(..)`: portrait only.
    // MP-OK: `LocalContext.IsMe(Owner)` before `AddVfxAnchoredToPortrait(..)`: VFX only.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [EventOption::new("TRIAL.pages.INITIAL.options.ACCEPT"), EventOption::new("TRIAL.pages.INITIAL.options.REJECT")];
        match event::choose_option(cx, me, "TRIAL.pages.INITIAL.description", &options)? {
            0 => Trial::accept(cx),
            _ => {
                // Reject
                let options = [EventOption::new("TRIAL.pages.REJECT.options.ACCEPT"), EventOption::new("TRIAL.pages.REJECT.options.DOUBLE_DOWN")];
                match event::choose_option(cx, me, "TRIAL.pages.REJECT.description", &options)? {
                    0 => Trial::accept(cx),
                    _ => {
                        // DoubleDown: `NAbandonRunConfirmPopup` -> `RunManager.Abandon()`. Choosing the
                        // option stands for confirming the popup (cancelling it returns to this same
                        // page, i.e. to not having chosen): the run ends as a loss.
                        // MP-APPROX: `ThatWillKillPlayerIf(_ => true)`: in a co-op run the chooser dies and
                        // the party goes on (abandoning would end every player's run).
                        if cx.is_multiplayer() {
                            CreatureCmd::kill(cx, me.creature(), true)?;
                        } else {
                            run::abandon(cx.g);
                        }
                        event::finish(cx, "TRIAL.pages.REJECT.description")
                    }
                }
            }
        }
    }
}
