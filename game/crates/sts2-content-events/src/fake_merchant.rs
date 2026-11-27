// PORT-STATUS: done
//! `FakeMerchant` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/FakeMerchant.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class FakeMerchant : EventModel
// {
//     public const int relicCost = 50;
//     private static readonly RelicModel[] _inventoryRelics = new RelicModel[9]
//     {
//         ModelDb.Relic<FakeAnchor>(),
//         ModelDb.Relic<FakeBloodVial>(),
//         ModelDb.Relic<FakeHappyFlower>(),
//         ModelDb.Relic<FakeLeesWaffle>(),
//         ModelDb.Relic<FakeMango>(),
//         ModelDb.Relic<FakeOrichalcum>(),
//         ModelDb.Relic<FakeSneckoEye>(),
//         ModelDb.Relic<FakeStrikeDummy>(),
//         ModelDb.Relic<FakeVenerableTeaSet>()
//     };
//     private static MerchantDialogueSet? _dialogue;
//     private MerchantInventory? _inventory;
//     private bool _startedFight;
//     public static MerchantDialogueSet Dialogue
//     {
//         get
//         {
//             if (_dialogue != null)
//             {
//                 return _dialogue;
//             }
//             LocTable table = LocManager.Instance.GetTable("events");
//             string keyPrefix = StringHelper.Slugify("FakeMerchant") + ".talk.";
//             IReadOnlyList<LocString> locStringsWithPrefix = table.GetLocStringsWithPrefix(keyPrefix);
//             _dialogue = MerchantDialogueSet.CreateFromLocStrings(locStringsWithPrefix);
//             return _dialogue;
//         }
//     }
//     public override EventLayoutType LayoutType => EventLayoutType.Custom;
//     public override bool IsShared => true;
//     public MerchantInventory Inventory
//     {
//         get
//         {
//             return _inventory;
//         }
//         private set
//         {
//             AssertMutable();
//             _inventory = value;
//         }
//     }
//     public bool StartedFight
//     {
//         get
//         {
//             return _startedFight;
//         }
//         private set
//         {
//             AssertMutable();
//             _startedFight = value;
//         }
//     }
//     public override IEnumerable<LocString> GameInfoOptions => Array.Empty<LocString>();
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return Array.Empty<EventOption>();
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex < 1)
//         {
//             return false;
//         }
//         if (runState.Players.Count > 1)
//         {
//             return false;
//         }
//         return runState.Players.All((Player player) => player.Gold >= 100 || player.Potions.Any((PotionModel potion) => potion is FoulPotion));
//     }
//     protected override Task BeforeEventStarted(bool isPreFinished)
//     {
//         Inventory = new MerchantInventory(Owner);
//         List<RelicModel> list = _inventoryRelics.ToList().UnstableShuffle(Rng).Take(6)
//             .ToList();
//         foreach (RelicModel item in list)
//         {
//             MerchantRelicEntry entry = new MerchantRelicEntry(item.ToMutable(), Owner);
//             Inventory.AddRelicEntry(entry);
//         }
//         return Task.CompletedTask;
//     }
//     public async Task FoulPotionThrown(FoulPotion potion)
//     {
//         if (LocalContext.IsMine(this) && Node is NFakeMerchant nFakeMerchant)
//         {
//             await nFakeMerchant.FoulPotionThrown();
//         }
//         StartedFight = true;
//         List<Reward> list = new List<Reward>();
//         foreach (Player player in Owner.RunState.Players)
//         {
//             list.Add(new RelicReward(ModelDb.Relic<FakeMerchantsRug>().ToMutable(), player));
//             FakeMerchant fakeMerchant = (FakeMerchant)RunManager.Instance.EventSynchronizer.GetEventForPlayer(player);
//             foreach (MerchantRelicEntry relicEntry in fakeMerchant.Inventory.RelicEntries)
//             {
//                 if (relicEntry.IsStocked || Owner.RunState.Players.Count > 1)
//                 {
//                     list.Add(new RelicReward(relicEntry.Model, player));
//                 }
//             }
//         }
//         EnterCombatWithoutExitingEvent<FakeMerchantEventEncounter>(list, shouldResumeAfterCombat: false);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::dotnet::round::round_half_even;

pub struct FakeMerchant;

/// `relicCost` (never read by the C#: each fake relic's `MerchantCost` is already 50).
pub const RELIC_COST: i32 = 50;

/// `_inventoryRelics`
const INVENTORY_RELICS: [RelicId; 9] = [
    RelicId::FakeAnchor,
    RelicId::FakeBloodVial,
    RelicId::FakeHappyFlower,
    RelicId::FakeLeesWaffle,
    RelicId::FakeMango,
    RelicId::FakeOrichalcum,
    RelicId::FakeSneckoEye,
    RelicId::FakeStrikeDummy,
    RelicId::FakeVenerableTeaSet,
];

/// `_inventory.RelicEntries`: event state slots `0..INVENTORY_SIZE`, one `MerchantRelicEntry` each,
/// packed as `(relic index + 1) | cost << 16`; 0 once the entry is no longer stocked (`Model == null`).
pub const INVENTORY_SIZE: usize = 6;
/// `_startedFight`
pub const STARTED_FIGHT: usize = 6;


fn pack(relic: RelicId, cost: i32) -> i32 {
    (relic.idx() as i32 + 1) | (cost << 16)
}

/// The stocked `MerchantRelicEntry`s in display order: (slot, relic, `_cost`).
pub fn stocked_entries(g: &Game) -> Vec<(usize, RelicId, i32)> {
    let s = event::state(g);
    (0..INVENTORY_SIZE).filter(|i| s.state[*i] != 0).map(|i| (i, RelicId::from_idx(((s.state[i] & 0xffff) - 1) as usize), s.state[i] >> 16)).collect()
}

/// `MerchantEntry.OnTryPurchaseWrapper(inventory)` for a `MerchantRelicEntry` of this event. The room is
/// an `EventRoom`, not a `MerchantRoom`: `Cost` is not passed through `Hook.ModifyMerchantPrice` and the
/// entry is never restocked (`ClearAfterPurchase`).
fn try_purchase(cx: &mut Cx, slot: usize, relic: RelicId, cost: i32) -> R<bool> {
    let me = event::owner(cx.g);
    // `!EnoughGold && !ignoreCost`
    if cost > cx.player(me).gold {
        return Ok(false);
    }
    // MerchantRelicEntry.OnTryPurchase
    PlayerCmd::lose_gold(cx, me, Dec::from_i32(cost))?;
    RelicCmd::obtain(cx, me, relic)?;
    // ClearAfterPurchase
    event::state_mut(cx.g).state[slot] = 0;
    hook::after_item_purchased(cx, me, &ShopEntryInfo::Relic(relic), cost)?;
    Ok(true)
}

/// `EventModel`'s room-entered notifications, which the framework sends when the first page is shown
/// (`event::choose_option` does this itself; this event's page is a merchant screen raised with
/// `cx.choose`). Same statements as the private `run::event::flush_enter_hooks`.
fn flush_enter_hooks(cx: &mut Cx) -> R {
    if event::state(cx.g).state_pending_enter {
        event::state_mut(cx.g).state_pending_enter = false;
        let room = run::room_info_for(RoomType::Event);
        hook::after_room_entered(cx, &room)?;
        event_b(EventId::FakeMerchant).after_event_started(cx)?;
    }
    Ok(())
}

impl FakeMerchant {
    /// `FoulPotionThrown(FoulPotion potion)`: the merchant drops the act; the fight's extra rewards are
    /// his rug and every relic still in stock. The caller must return right after this.
    pub fn foul_potion_thrown(cx: &mut Cx) -> R {
        event::state_mut(cx.g).state[STARTED_FIGHT] = 1;
        // MP-OK: `LocalContext.IsMine(this) && Node is NFakeMerchant`: the merchant node's animation only.
        // MP-APPROX: `foreach (Player player in Owner.RunState.Players)` over every player's event
        // MP-APPROX: (`EventSynchronizer.GetEventForPlayer(player)`): unreachable with more than one player
        // (`IsAllowed` is false when `Players.Count > 1`), and a `Reward` carries no player; the owner's
        // event and rewards only.
        let mut list = vec![Reward::relic(RelicId::FakeMerchantsRug)];
        // MP-OK: `relicEntry.IsStocked || Owner.RunState.Players.Count > 1`: always one player here
        // (see `is_allowed`), so the stocked entries.
        for (_, relic, _) in stocked_entries(cx.g) {
            list.push(Reward::relic(relic));
        }
        event::enter_combat(cx, EncounterId::FakeMerchantEventEncounter, list, false)
    }
}

// DROPPED: `Dialogue` (merchant talk lines), `LayoutType`, `GameInfoOptions`, the `NFakeMerchant` node.
// MP: `IsShared => true`: one event for the party; its logic runs for the owner.
impl EventBehavior for FakeMerchant {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    /// The Foul Potion is thrown from the belt while the merchant's screen is open
    /// (`FoulPotion.OnUse` -> `FoulPotionThrown`); the screen then gives way to the fight.
    fn foul_potion_thrown(&self, cx: &mut Cx) -> R {
        FakeMerchant::foul_potion_thrown(cx)
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index < 1 {
            return false;
        }
        // MP: `if (runState.Players.Count > 1) return false;`
        if g.players.len() > 1 {
            return false;
        }
        // MP: `runState.Players.All(player => player.Gold >= 100 || player.Potions.Any(potion is FoulPotion))`
        g.player_ids().all(|pl| g.player(pl).gold >= 100 || g.player(pl).potions.iter().flatten().any(|p| p.id == PotionId::FoulPotion))
    }

    fn before_event_started(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // `_inventoryRelics.ToList().UnstableShuffle(Rng).Take(6)`
        let mut list = INVENTORY_RELICS.to_vec();
        event::with_rng(cx, |r| r.shuffle(&mut list));
        for (i, item) in list.into_iter().take(INVENTORY_SIZE).enumerate() {
            // `new MerchantRelicEntry(relic, Owner)` -> `SetModel` -> `CalcCost()`:
            // `(int)Math.Round((float)Model.MerchantCost * PlayerRng.Shops.NextFloat(0.85f, 1.15f))`
            let roll = cx.player_rng(me, PStream::Shops).next_float_range(0.85, 1.15);
            let cost = round_half_even((shop::relic_merchant_cost(item) as f32 * roll) as f64) as i32;
            event::state_mut(cx.g).state[i] = pack(item, cost);
        }
        Ok(())
    }

    /// `GenerateInitialOptions` is empty: the event is the custom merchant screen (`NFakeMerchant`). The
    /// player buys from the inventory until leaving through the proceed button (skip), or throws a Foul
    /// Potion at the merchant, which the C# allows while the inventory is closed
    /// (`FoulPotion.PassesCustomUsabilityCheck`).
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        flush_enter_hooks(cx)?;
        loop {
            let list = stocked_entries(cx.g);
            let gold = cx.player(me).gold;
            let items: Vec<ChoiceItem> =
                list.iter().map(|(_, relic, cost)| ChoiceItem::ShopEntry { entry: ShopEntryInfo::Relic(*relic), cost: *cost, affordable: *cost <= gold }).collect();
            let req = ChoiceRequest {
                player: me,
                kind: SelectKind::Shop,
                cards: Vec::new(),
                option_count: items.len() as u16,
                min: 1,
                max: 1,
                can_skip: true,
                source: None,
                prompt: Prompt::None,
                pile: PileType::None,
                groups: Vec::new(),
                items,
                page: Some("FAKE_MERCHANT".to_string()),
                board: None,
            };
            // Skip: the proceed button (`HideScreen` opens the map).
            let Some(&pick) = cx.choose(req)?.first() else { break };
            let pick = pick as usize;
            let (slot, relic, cost) = list[pick];
            try_purchase(cx, slot, relic, cost)?;
            if cx.lost {
                break;
            }
        }
        event::finish(cx, "FAKE_MERCHANT")
    }
}
