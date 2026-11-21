// PORT-STATUS: done
//! `EndlessConveyor` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/EndlessConveyor.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class EndlessConveyor : EventModel
// {
//     private record struct Dish(string id, Func<Task> action, IEnumerable<IHoverTip> hoverTips, float weight)
//     {
//         public readonly string id = id;
//         public readonly LocString title = new LocString("events", "ENDLESS_CONVEYOR.DISHES." + id + ".title");
//         public readonly string optionKey = "ENDLESS_CONVEYOR.pages.ALL.options." + id;
//         public readonly IEnumerable<IHoverTip> hoverTips = hoverTips;
//         public readonly float weight = weight;
//         public readonly Func<Task> action = action;
//     }
//     private const string _currentDishTitleKey = "CurrentDishTitle";
//     private const string _lastDishTitleKey = "LastDishTitle";
//     private const string _goldenFyshGoldKey = "GoldenFyshGold";
//     private const string _clamRollHealKey = "ClamRollHeal";
//     private const string _caviarMaxHpKey = "CaviarMaxHp";
//     private string _lastDishId = "";
//     private int _numOfGrabs;
//     private Dish _currentDish;
//     private int NumOfGrabs
//     {
//         get
//         {
//             return _numOfGrabs;
//         }
//         set
//         {
//             AssertMutable();
//             _numOfGrabs = value;
//         }
//     }
//     private Dish CurrentDish
//     {
//         get
//         {
//             return _currentDish;
//         }
//         set
//         {
//             AssertMutable();
//             _currentDish = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[6]
//     {
//         new GoldVar(40),
//         new GoldVar("GoldenFyshGold", 75),
//         new HealVar("ClamRollHeal", 10m),
//         new MaxHpVar("CaviarMaxHp", 4m),
//         new StringVar("CurrentDishTitle"),
//         new StringVar("LastDishTitle")
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Gold >= 120);
//     }
//     public override void CalculateVars()
//     {
//         RollDish();
//         ((StringVar)DynamicVars["CurrentDishTitle"]).StringValue = CurrentDish.title.GetFormattedText();
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             GenerateGrabSomethingOffTheBeltOption(),
//             new EventOption(this, ObserveChef, "ENDLESS_CONVEYOR.pages.INITIAL.options.OBSERVE_CHEF")
//         });
//     }
//     private async Task GrabSomethingOffTheBelt()
//     {
//         if (_currentDish.id != "GOLDEN_FYSH")
//         {
//             await PlayerCmd.LoseGold(DynamicVars.Gold.IntValue, Owner, GoldLossType.Spent);
//         }
//         await CurrentDish.action();
//         RollDish();
//         ((StringVar)DynamicVars["LastDishTitle"]).StringValue = ((StringVar)DynamicVars["CurrentDishTitle"]).StringValue;
//         ((StringVar)DynamicVars["CurrentDishTitle"]).StringValue = CurrentDish.title.GetFormattedText();
//         SetEventState(L10NLookup("ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             GenerateGrabSomethingOffTheBeltOption(),
//             new EventOption(this, Leave, "ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.options.LEAVE")
//         }));
//     }
//     private EventOption GenerateGrabSomethingOffTheBeltOption()
//     {
//         if (Owner.Gold >= DynamicVars.Gold.IntValue)
//         {
//             return new EventOption(this, GrabSomethingOffTheBelt, _currentDish.optionKey, _currentDish.hoverTips);
//         }
//         return new EventOption(this, null, "ENDLESS_CONVEYOR.pages.ALL.options.LOCKED");
//     }
//     private async Task ClamRoll()
//     {
//         await CreatureCmd.Heal(Owner.Creature, DynamicVars["ClamRollHeal"].IntValue);
//     }
//     private async Task Caviar()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars["CaviarMaxHp"].IntValue);
//     }
//     private async Task SuspiciousCondiment()
//     {
//         IEnumerable<PotionModel> items = Owner.Character.PotionPool.GetUnlockedPotions(Owner.UnlockState).Concat(ModelDb.PotionPool<SharedPotionPool>().GetUnlockedPotions(Owner.UnlockState));
//         PotionModel potionModel = Owner.PlayerRng.Rewards.NextItem(items);
//         if (potionModel != null)
//         {
//             await RewardsCmd.OfferCustom(Owner, new List<Reward>(1)
//             {
//                 new PotionReward(potionModel.ToMutable(), Owner)
//             });
//         }
//     }
//     private async Task JellyLiver()
//     {
//         CardModel cardModel = (await CardSelectCmd.FromDeckForTransformation(Owner, new CardSelectorPrefs(CardSelectorPrefs.TransformSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.TransformToRandom(cardModel, Rng, CardPreviewStyle.EventLayout);
//         }
//     }
//     private async Task SeapunkSalad()
//     {
//         CardModel card = Owner.RunState.CreateCard<FeedingFrenzy>(Owner);
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 1.2f, CardPreviewStyle.EventLayout);
//     }
//     private async Task FriedEel()
//     {
//         CardCreationOptions options = CardCreationOptions.ForNonCombatWithDefaultOdds(new _003C_003Ez__ReadOnlySingleElementList<CardPoolModel>(ModelDb.CardPool<ColorlessCardPool>()));
//         CardModel card = CardFactory.CreateForReward(Owner, 1, options).First().Card;
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(card, PileType.Deck), 1.2f, CardPreviewStyle.EventLayout);
//     }
//     private async Task GoldenFysh()
//     {
//         await PlayerCmd.GainGold(DynamicVars["GoldenFyshGold"].BaseValue, Owner);
//     }
//     private Task SpicySnappy()
//     {
//         List<CardModel> list = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList();
//         if (list.Count != 0)
//         {
//             CardModel card = Rng.NextItem(list);
//             CardCmd.Upgrade(card);
//         }
//         return Task.CompletedTask;
//     }
//     private void RollDish()
//     {
//         NumOfGrabs++;
//         if (NumOfGrabs % 5 == 0)
//         {
//             _lastDishId = "SEAPUNK_SALAD";
//             _currentDish = new Dish("SEAPUNK_SALAD", SeapunkSalad, HoverTipFactory.FromCardWithCardHoverTips<FeedingFrenzy>(), 0f);
//             return;
//         }
//         int num = 4;
//         List<Dish> list = new List<Dish>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<Dish> span = CollectionsMarshal.AsSpan(list);
//         int num2 = 0;
//         span[num2] = new Dish("CAVIAR", Caviar, Array.Empty<IHoverTip>(), 6f);
//         num2++;
//         span[num2] = new Dish("SPICY_SNAPPY", SpicySnappy, Array.Empty<IHoverTip>(), 3f);
//         num2++;
//         span[num2] = new Dish("JELLY_LIVER", JellyLiver, new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Transform)), 3f);
//         num2++;
//         span[num2] = new Dish("FRIED_EEL", FriedEel, Array.Empty<IHoverTip>(), 3f);
//         List<Dish> list2 = list;
//         if (Owner.HasOpenPotionSlots)
//         {
//             list2.Add(new Dish("SUSPICIOUS_CONDIMENT", SuspiciousCondiment, Array.Empty<IHoverTip>(), 3f));
//         }
//         if (Owner.Creature.CurrentHp != Owner.Creature.MaxHp)
//         {
//             list2.Add(new Dish("CLAM_ROLL", ClamRoll, Array.Empty<IHoverTip>(), 6f));
//         }
//         if (NumOfGrabs > 1)
//         {
//             list2.Add(new Dish("GOLDEN_FYSH", GoldenFysh, Array.Empty<IHoverTip>(), 1f));
//         }
//         list2.RemoveAll((Dish d) => d.id == _lastDishId);
//         float num3 = 0f;
//         foreach (Dish item in list2)
//         {
//             num3 += item.weight;
//         }
//         float num4 = Rng.NextFloat() * num3;
//         float num5 = 0f;
//         foreach (Dish item2 in list2)
//         {
//             num5 += item2.weight;
//             if (num4 < num5)
//             {
//                 _lastDishId = item2.id;
//                 _currentDish = item2;
//                 break;
//             }
//         }
//     }
//     private Task ObserveChef()
//     {
//         IEnumerable<CardModel> enumerable = Owner.Deck.Cards.Where((CardModel c) => c.IsUpgradable);
//         IEnumerable<CardModel> enumerable2 = (enumerable as CardModel[]) ?? enumerable.ToArray();
//         if (enumerable2.Any())
//         {
//             CardCmd.Upgrade(Rng.NextItem(enumerable2));
//         }
//         SetEventFinished(L10NLookup("ENDLESS_CONVEYOR.pages.OBSERVE_CHEF.description"));
//         return Task.CompletedTask;
//     }
//     private Task Leave()
//     {
//         SetEventFinished(L10NLookup("ENDLESS_CONVEYOR.pages.LEAVE.description"));
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EndlessConveyor;

/// `_numOfGrabs`
const NUM_OF_GRABS: usize = 0;
/// `_currentDish` as a [`Dish`] discriminant (0 = `default(Dish)`, before the first roll).
const CURRENT_DISH: usize = 1;
/// `_lastDishId` as a [`Dish`] discriminant (0 = `""`).
const LAST_DISH_ID: usize = 2;

/// The `Dish` records built in `RollDish`, identified by their `id`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dish {
    Caviar = 1,
    SpicySnappy = 2,
    JellyLiver = 3,
    FriedEel = 4,
    SuspiciousCondiment = 5,
    ClamRoll = 6,
    GoldenFysh = 7,
    SeapunkSalad = 8,
}

impl Dish {
    fn from_i32(v: i32) -> Dish {
        match v {
            1 => Dish::Caviar,
            2 => Dish::SpicySnappy,
            3 => Dish::JellyLiver,
            4 => Dish::FriedEel,
            5 => Dish::SuspiciousCondiment,
            6 => Dish::ClamRoll,
            7 => Dish::GoldenFysh,
            8 => Dish::SeapunkSalad,
            _ => panic!("no current dish"),
        }
    }
    /// `Dish.id`
    pub fn id(self) -> &'static str {
        match self {
            Dish::Caviar => "CAVIAR",
            Dish::SpicySnappy => "SPICY_SNAPPY",
            Dish::JellyLiver => "JELLY_LIVER",
            Dish::FriedEel => "FRIED_EEL",
            Dish::SuspiciousCondiment => "SUSPICIOUS_CONDIMENT",
            Dish::ClamRoll => "CLAM_ROLL",
            Dish::GoldenFysh => "GOLDEN_FYSH",
            Dish::SeapunkSalad => "SEAPUNK_SALAD",
        }
    }
    /// `Dish.optionKey`
    fn option_key(self) -> String {
        format!("ENDLESS_CONVEYOR.pages.ALL.options.{}", self.id())
    }
}

/// `RollDish()`
fn roll_dish(cx: &mut Cx) {
    let me = event::owner(cx.g);
    event::state_mut(cx.g).state[NUM_OF_GRABS] += 1;
    let num_of_grabs = event::state(cx.g).state[NUM_OF_GRABS];
    if num_of_grabs % 5 == 0 {
        let s = event::state_mut(cx.g);
        s.state[LAST_DISH_ID] = Dish::SeapunkSalad as i32;
        s.state[CURRENT_DISH] = Dish::SeapunkSalad as i32;
        return;
    }
    let mut list: Vec<(Dish, f32)> = vec![(Dish::Caviar, 6.0), (Dish::SpicySnappy, 3.0), (Dish::JellyLiver, 3.0), (Dish::FriedEel, 3.0)];
    if PotionCmd::has_open_potion_slots(cx.g, me) {
        list.push((Dish::SuspiciousCondiment, 3.0));
    }
    let player = me.creature();
    if cx.creature(player).hp != cx.creature(player).max_hp {
        list.push((Dish::ClamRoll, 6.0));
    }
    if num_of_grabs > 1 {
        list.push((Dish::GoldenFysh, 1.0));
    }
    let last = event::state(cx.g).state[LAST_DISH_ID];
    list.retain(|(d, _)| *d as i32 != last);
    let mut num3 = 0f32;
    for (_, weight) in &list {
        num3 += *weight;
    }
    let num4 = event::with_rng(cx, |r| r.next_float(1.0)) * num3;
    let mut num5 = 0f32;
    for (dish, weight) in &list {
        num5 += *weight;
        if num4 < num5 {
            let s = event::state_mut(cx.g);
            s.state[LAST_DISH_ID] = *dish as i32;
            s.state[CURRENT_DISH] = *dish as i32;
            break;
        }
    }
}

/// `CurrentDish.action()`
fn dish_action(cx: &mut Cx, dish: Dish) -> R {
    let me = event::owner(cx.g);
    match dish {
        Dish::ClamRoll => {
            let heal = event::var_int(cx.g, "ClamRollHeal");
            CreatureCmd::heal(cx, me.creature(), Dec::from_i32(heal))?;
        }
        Dish::Caviar => {
            let max_hp = event::var_int(cx.g, "CaviarMaxHp");
            CreatureCmd::gain_max_hp(cx, me.creature(), Dec::from_i32(max_hp))?;
        }
        Dish::SuspiciousCondiment => {
            // `Character.PotionPool.GetUnlockedPotions(..).Concat(SharedPotionPool.GetUnlockedPotions(..))`
            let items = relic_bag::potion_options(cx.g, me, &[]);
            let potion_model = cx.player_rng(me, PStream::Rewards).next_item(&items);
            if let Some(p) = potion_model {
                rewards::offer_custom(cx, me, vec![Reward::potion(p)])?;
            }
        }
        Dish::JellyLiver => {
            let card_model = CardSelectCmd::from_deck_for_transformation(cx, me, Prefs::transform(1))?.first().copied();
            if let Some(c) = card_model {
                CardCmd::transform_to_random(cx, c, RngSel::Event)?;
            }
        }
        Dish::SeapunkSalad => {
            let card = run::create_card(cx.g, me, CardId::FeedingFrenzy);
            CardPileCmd::add_to(cx, card, PileType::Deck)?;
        }
        Dish::FriedEel => {
            let options = CardCreationOptions::for_non_combat_with_default_odds(vec![CardPoolId::ColorlessCardPool], CardFilter::None);
            let card = rewards::create_for_reward(cx, me, 1, &options)?[0];
            CardPileCmd::add_to(cx, card, PileType::Deck)?;
        }
        Dish::GoldenFysh => {
            let gold = event::var(cx.g, "GoldenFyshGold");
            PlayerCmd::gain_gold(cx, me, gold)?;
        }
        Dish::SpicySnappy => {
            let list: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
            if !list.is_empty() {
                let card = event::with_rng(cx, |r| r.next_item(&list)).expect("card");
                CardCmd::upgrade(cx.g, card);
            }
        }
    }
    Ok(())
}

/// `GenerateGrabSomethingOffTheBeltOption()`
fn generate_grab_something_off_the_belt_option(cx: &Cx) -> EventOption {
    let me = event::owner(cx.g);
    if cx.player(me).gold >= event::var_int(cx.g, "Gold") {
        return EventOption::new(Dish::from_i32(event::state(cx.g).state[CURRENT_DISH]).option_key());
    }
    EventOption::locked("ENDLESS_CONVEYOR.pages.ALL.options.LOCKED")
}

/// `Dish.title` (`new LocString("events", "ENDLESS_CONVEYOR.DISHES." + id + ".title")`) as a string var value.
fn dish_title(dish: Dish) -> String {
    format!("@events:ENDLESS_CONVEYOR.DISHES.{}.title", dish.id())
}

/// `((StringVar)DynamicVars["CurrentDishTitle"]).StringValue = CurrentDish.title.GetFormattedText()`. Display only.
fn set_current_dish_title(cx: &mut Cx) {
    let current = Dish::from_i32(event::state(cx.g).state[CURRENT_DISH]);
    event::set_str_var(cx.g, "CurrentDishTitle", dish_title(current));
}

impl EventBehavior for EndlessConveyor {
    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Gold >= 120)`
        g.player_ids().all(|p| g.player(p).gold >= 120)
    }

    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Gold", dec!(40));
        event::set_var(cx.g, "GoldenFyshGold", dec!(75));
        event::set_var(cx.g, "ClamRollHeal", dec!(10));
        event::set_var(cx.g, "CaviarMaxHp", dec!(4));
        roll_dish(cx);
        set_current_dish_title(cx);
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let options = [generate_grab_something_off_the_belt_option(cx), EventOption::new("ENDLESS_CONVEYOR.pages.INITIAL.options.OBSERVE_CHEF")];
        if event::choose_option(cx, me, "ENDLESS_CONVEYOR.pages.INITIAL.description", &options)? == 1 {
            // ObserveChef
            let enumerable: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
            if !enumerable.is_empty() {
                let card = event::with_rng(cx, |r| r.next_item(&enumerable)).expect("card");
                CardCmd::upgrade(cx.g, card);
            }
            return event::finish(cx, "ENDLESS_CONVEYOR.pages.OBSERVE_CHEF.description");
        }
        loop {
            // GrabSomethingOffTheBelt
            let current = Dish::from_i32(event::state(cx.g).state[CURRENT_DISH]);
            if current != Dish::GoldenFysh {
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::lose_gold(cx, me, Dec::from_i32(gold))?;
            }
            dish_action(cx, current)?;
            roll_dish(cx);
            // `LastDishTitle` = the previous `CurrentDishTitle` (the dish just eaten).
            event::set_str_var(cx.g, "LastDishTitle", dish_title(current));
            set_current_dish_title(cx);
            let options =
                [generate_grab_something_off_the_belt_option(cx), EventOption::new("ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.options.LEAVE")];
            if event::choose_option(cx, me, "ENDLESS_CONVEYOR.pages.GRAB_SOMETHING_OFF_THE_BELT.description", &options)? == 1 {
                // Leave
                return event::finish(cx, "ENDLESS_CONVEYOR.pages.LEAVE.description");
            }
        }
    }
}
