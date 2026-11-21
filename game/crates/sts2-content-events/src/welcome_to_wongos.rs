// PORT-STATUS: done
//! `WelcomeToWongos` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/WelcomeToWongos.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class WelcomeToWongos : EventModel
// {
//     private const int _wongoPointsForBadge = 2000;
//     private const string _bargainBinCostKey = "BargainBinCost";
//     private const string _featuredItemCostKey = "FeaturedItemCost";
//     private const string _mysteryBoxCostKey = "MysteryBoxCost";
//     private const string _mysteryBoxRelicCountKey = "MysteryBoxRelicCount";
//     private const string _mysteryBoxCombatCountKey = "MysteryBoxCombatCount";
//     private const string _wongoPointAmountKey = "WongoPointAmount";
//     private const string _remainingWongoPointAmountKey = "RemainingWongoPointAmount";
//     private const string _totalWongoBadgeAmountKey = "TotalWongoBadgeAmount";
//     private const string _randomRelicKey = "RandomRelic";
//     private RelicModel? _featuredItem;
//     private RelicModel? FeaturedItem
//     {
//         get
//         {
//             return _featuredItem;
//         }
//         set
//         {
//             AssertMutable();
//             _featuredItem = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[9]
//     {
//         new DynamicVar("BargainBinCost", 100m),
//         new DynamicVar("MysteryBoxCost", 300m),
//         new DynamicVar("FeaturedItemCost", 200m),
//         new DynamicVar("MysteryBoxRelicCount", 3m),
//         new DynamicVar("MysteryBoxCombatCount", 5m),
//         new DynamicVar("WongoPointAmount", 0m),
//         new DynamicVar("RemainingWongoPointAmount", 0m),
//         new DynamicVar("TotalWongoBadgeAmount", 0m),
//         new StringVar("RandomRelic")
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex == 1)
//         {
//             return runState.Players.All((Player p) => p.Gold >= 100);
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         Player owner = Owner;
//         FeaturedItem = RelicFactory.PullNextRelicFromFront(owner, RelicRarity.Rare, (RelicModel r) => r.IsAllowedInShops);
//         ((StringVar)DynamicVars["RandomRelic"]).StringValue = FeaturedItem.Title.GetFormattedText();
//         List<EventOption> list = new List<EventOption>();
//         if ((decimal)owner.Gold >= DynamicVars["BargainBinCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, BuyBargainBin, "WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN"));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN_LOCKED"));
//         }
//         if ((decimal)owner.Gold >= DynamicVars["FeaturedItemCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, BuyFeaturedItem, "WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM", FeaturedItem.HoverTips));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM_LOCKED"));
//         }
//         if ((decimal)owner.Gold >= DynamicVars["MysteryBoxCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, BuyMysteryBox, "WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX"));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX_LOCKED"));
//         }
//         list.Add(new EventOption(this, Leave, "WELCOME_TO_WONGOS.pages.INITIAL.options.LEAVE"));
//         return list;
//     }
//     private async Task<LocString> CheckObtainWongoBadge(int pointsEarned)
//     {
//         int wongoPoints = SaveManager.Instance.Progress.WongoPoints;
//         int num = wongoPoints % 2000;
//         int num2 = num + pointsEarned;
//         int num3 = wongoPoints + pointsEarned;
//         DynamicVars["WongoPointAmount"].BaseValue = num2;
//         DynamicVars["RemainingWongoPointAmount"].BaseValue = 2000 - num2;
//         DynamicVars["TotalWongoBadgeAmount"].BaseValue = num3 / 2000;
//         Owner.ExtraFields.WongoPoints = pointsEarned;
//         if (num2 >= 2000)
//         {
//             await RelicCmd.Obtain<WongoCustomerAppreciationBadge>(Owner);
//             return L10NLookup("WELCOME_TO_WONGOS.pages.AFTER_BUY_RECEIVE_BADGE.description");
//         }
//         if (DynamicVars["TotalWongoBadgeAmount"].BaseValue > 0m)
//         {
//             return L10NLookup("WELCOME_TO_WONGOS.pages.AFTER_BUY_BADGE_COUNTER.description");
//         }
//         return L10NLookup("WELCOME_TO_WONGOS.pages.AFTER_BUY.description");
//     }
//     private async Task BuyBargainBin()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["BargainBinCost"].BaseValue, Owner, GoldLossType.Spent);
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner, RelicRarity.Common, (RelicModel r) => r.IsAllowedInShops).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         SetEventFinished(await CheckObtainWongoBadge(32));
//     }
//     private async Task BuyMysteryBox()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["MysteryBoxCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain<WongosMysteryTicket>(Owner);
//         SetEventFinished(await CheckObtainWongoBadge(8));
//     }
//     private async Task BuyFeaturedItem()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["FeaturedItemCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain(FeaturedItem.ToMutable(), Owner);
//         SetEventFinished(await CheckObtainWongoBadge(16));
//     }
//     private async Task Leave()
//     {
//         Player owner = Owner;
//         CardModel cardModel = Rng.NextItem(owner.Deck.Cards.Where((CardModel c) => c.IsUpgraded));
//         if (cardModel != null)
//         {
//             CardCmd.Downgrade(cardModel);
//             CardCmd.Preview(cardModel);
//             await Cmd.CustomScaledWait(0.5f, 1.2f);
//         }
//         SetEventFinished(L10NLookup("WELCOME_TO_WONGOS.pages.LEAVE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WelcomeToWongos;

// `_featuredItem` is a local of `run` (the function replays from the event's start).
// DROPPED: `Owner.ExtraFields.WongoPoints = pointsEarned`: only added to the profile's progress when the run ends.

/// `_wongoPointsForBadge`
const WONGO_POINTS_FOR_BADGE: i32 = 2000;

/// `SaveManager.Instance.Progress.WongoPoints`: points earned in earlier runs of the profile.
/// There is no profile here, so every run starts from a fresh one.
fn progress_wongo_points() -> i32 {
    0
}

/// `RelicModel.IsAllowedInShops` filter of the two pulls.
fn allowed_in_shops(_: &Game, r: RelicId) -> bool {
    r.def().allowed_in_shops
}

/// `CheckObtainWongoBadge(pointsEarned)`: returns the final page's key.
fn check_obtain_wongo_badge(cx: &mut Cx, points_earned: i32) -> R<&'static str> {
    let me = event::owner(cx.g);
    let wongo_points = progress_wongo_points();
    let num = wongo_points % WONGO_POINTS_FOR_BADGE;
    let num2 = num + points_earned;
    let num3 = wongo_points + points_earned;
    event::set_var(cx.g, "WongoPointAmount", Dec::from_i32(num2));
    event::set_var(cx.g, "RemainingWongoPointAmount", Dec::from_i32(WONGO_POINTS_FOR_BADGE - num2));
    event::set_var(cx.g, "TotalWongoBadgeAmount", Dec::from_i32(num3 / WONGO_POINTS_FOR_BADGE));
    if num2 >= WONGO_POINTS_FOR_BADGE {
        RelicCmd::obtain(cx, me, RelicId::WongoCustomerAppreciationBadge)?;
        return Ok("WELCOME_TO_WONGOS.pages.AFTER_BUY_RECEIVE_BADGE.description");
    }
    if event::var(cx.g, "TotalWongoBadgeAmount") > Dec::ZERO {
        return Ok("WELCOME_TO_WONGOS.pages.AFTER_BUY_BADGE_COUNTER.description");
    }
    Ok("WELCOME_TO_WONGOS.pages.AFTER_BUY.description")
}

impl EventBehavior for WelcomeToWongos {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "BargainBinCost", dec!(100));
        event::set_var(cx.g, "MysteryBoxCost", dec!(300));
        event::set_var(cx.g, "FeaturedItemCost", dec!(200));
        event::set_var(cx.g, "MysteryBoxRelicCount", dec!(3));
        event::set_var(cx.g, "MysteryBoxCombatCount", dec!(5));
        event::set_var(cx.g, "WongoPointAmount", dec!(0));
        event::set_var(cx.g, "RemainingWongoPointAmount", dec!(0));
        event::set_var(cx.g, "TotalWongoBadgeAmount", dec!(0));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index == 1 {
            // MP: `runState.Players.All(p => p.Gold >= 100)`
            return g.player_ids().all(|p| g.player(p).gold >= 100);
        }
        false
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let featured_item = relic_bag::pull_next_relic_from_front_filtered(cx.g, me, RelicRarity::Rare, &allowed_in_shops);
        event::set_str_var(cx.g, "RandomRelic", featured_item.title());
        let gold = Dec::from_i32(cx.player(me).gold);
        let mut list = Vec::new();
        if gold >= event::var(cx.g, "BargainBinCost") {
            list.push(EventOption::new("WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN"));
        } else {
            list.push(EventOption::locked("WELCOME_TO_WONGOS.pages.INITIAL.options.BARGAIN_BIN_LOCKED"));
        }
        if gold >= event::var(cx.g, "FeaturedItemCost") {
            list.push(EventOption::new("WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM").with_relic(featured_item));
        } else {
            list.push(EventOption::locked("WELCOME_TO_WONGOS.pages.INITIAL.options.FEATURED_ITEM_LOCKED"));
        }
        if gold >= event::var(cx.g, "MysteryBoxCost") {
            list.push(EventOption::new("WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX"));
        } else {
            list.push(EventOption::locked("WELCOME_TO_WONGOS.pages.INITIAL.options.MYSTERY_BOX_LOCKED"));
        }
        list.push(EventOption::new("WELCOME_TO_WONGOS.pages.INITIAL.options.LEAVE"));
        match event::choose_option(cx, me, "WELCOME_TO_WONGOS.pages.INITIAL.description", &list)? {
            0 => {
                // BuyBargainBin
                let cost = event::var(cx.g, "BargainBinCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                let relic = relic_bag::pull_next_relic_from_front_filtered(cx.g, me, RelicRarity::Common, &allowed_in_shops);
                RelicCmd::obtain(cx, me, relic)?;
                let page = check_obtain_wongo_badge(cx, 32)?;
                event::finish(cx, page)
            }
            1 => {
                // BuyFeaturedItem
                let cost = event::var(cx.g, "FeaturedItemCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                RelicCmd::obtain(cx, me, featured_item)?;
                let page = check_obtain_wongo_badge(cx, 16)?;
                event::finish(cx, page)
            }
            2 => {
                // BuyMysteryBox
                let cost = event::var(cx.g, "MysteryBoxCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                RelicCmd::obtain(cx, me, RelicId::WongosMysteryTicket)?;
                let page = check_obtain_wongo_badge(cx, 8)?;
                event::finish(cx, page)
            }
            _ => {
                // Leave
                let upgraded: Vec<CardUid> = cx.player(me).deck.iter().copied().filter(|c| cx.card(*c).is_upgraded()).collect();
                let card_model = event::with_rng(cx, |r| r.next_item(&upgraded));
                if let Some(c) = card_model {
                    CardCmd::downgrade(cx.g, c);
                }
                event::finish(cx, "WELCOME_TO_WONGOS.pages.LEAVE.description")
            }
        }
    }
}
