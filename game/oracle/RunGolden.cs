// Run-layer goldens: run setup (acts, rooms, relic grab bags) and scripted roll sequences, produced by
// the original factories / odds / grab bag / merchant classes (compiled verbatim, see oracle.csproj) on
// the stub model layer (ModelStubs.cs + ModelData.g.cs).
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using MegaCrit.Sts2.Core.Entities.Cards;
using MegaCrit.Sts2.Core.Entities.Merchant;
using MegaCrit.Sts2.Core.Entities.Players;
using MegaCrit.Sts2.Core.Entities.Relics;
using MegaCrit.Sts2.Core.Factories;
using MegaCrit.Sts2.Core.Helpers;
using MegaCrit.Sts2.Core.Map;
using MegaCrit.Sts2.Core.Models;
using MegaCrit.Sts2.Core.Models.CardPools;
using MegaCrit.Sts2.Core.Odds;
using MegaCrit.Sts2.Core.Random;
using MegaCrit.Sts2.Core.Rooms;
using MegaCrit.Sts2.Core.Runs;
using MegaCrit.Sts2.Core.Runs.History;
using MegaCrit.Sts2.Core.Saves.Runs;
using MegaCrit.Sts2.Core.TestSupport;
using MegaCrit.Sts2.Core.Unlocks;

public static class RunGolden
{
    static readonly string[] Characters = { "Ironclad", "Silent", "Regent", "Necrobinder", "Defect" };
    static readonly int[] Ascensions = { 0, 3, 6, 10 };

    // Index tables: goldens refer to models by index into these (entries in ModelData.g.cs order).
    static List<string> _cardEntries, _relicEntries, _potionEntries, _eventEntries, _encounterEntries;
    static Dictionary<ModelId, int> _idx;

    static void BuildTables()
    {
        _idx = new Dictionary<ModelId, int>();
        List<string> T<M>() where M : AbstractModel
        {
            var l = new List<string>();
            foreach (M m in ModelDb.AllOf<M>()) { _idx[m.Id] = l.Count; l.Add(m.Id.Entry); }
            return l;
        }
        _cardEntries = T<CardModel>(); _relicEntries = T<RelicModel>(); _potionEntries = T<PotionModel>();
        _eventEntries = T<EventModel>(); _encounterEntries = T<EncounterModel>();
    }

    static int I(AbstractModel m) => _idx[m.Id];
    static object IN(AbstractModel m) => m == null ? null : (object)_idx[m.Id];
    static uint F(float f) => BitConverter.SingleToUInt32Bits(f);

    public static void Run(string outDir, JsonSerializerOptions opts)
    {
        BuildTables();
        File.WriteAllText(Path.Combine(outDir, "run_setup.json"), JsonSerializer.Serialize(Setup(), opts));
        File.WriteAllText(Path.Combine(outDir, "rolls.json"), JsonSerializer.Serialize(Rolls(), opts));
    }

    // ------------------------------------------------------------------ a fresh run

    sealed class Fresh
    {
        public RunState State;
        public Player Player;
        public List<ActModel> CanonicalActs;
    }

    // A brand-new singleplayer run, as the game builds it:
    //   StartRunLobby.BeginRunLocally: `new Rng(hash(seed), "act_selection")`, `ActModel.GetRandomList(rng, unlockState, false)`
    //   NGame.StartNewSingleplayerRun: `RunState.CreateForNewRun([Player.CreateForNewRun(character, unlockState, 1uL)], acts.Select(a => a.ToMutable()).ToList(), ...)`
    //   RunManager.SetUpNewSingleplayer: InitializeNewRun() (both relic grab bags, ascension effects), GenerateRooms()
    static Fresh NewRun(string seed, string character, int ascension)
    {
        TestMode.IsOn = false;
        MegaCrit.Sts2.Core.Hooks.Hook.CourierOwned = false;
        RunManager.Instance.CleanUp();
        UnlockState unlockState = UnlockState.all;
        Rng rng = new Rng((uint)StringHelper.GetDeterministicHashCode(seed), "act_selection");
        List<ActModel> list = ActModel.GetRandomList(rng, unlockState, false).ToList();
        Player player = new Player(ModelDb.CharacterByName(character), unlockState, 1uL);
        RunState runState = RunState.CreateForNewRun(new _003C_003Ez__ReadOnlySingleElementList<Player>(player), list.Select((ActModel a) => a.ToMutable()).ToList(), GameMode.Standard, ascension, seed);
        RunManager.Instance.SetUpNewSingleplayer(runState);
        return new Fresh { State = runState, Player = player, CanonicalActs = list };
    }

    // Counters of every rng stream: the 12 RunRngType streams in declaration order, then Rewards, Shops, Transformations.
    static int[] Counters(Fresh f)
    {
        RunRngSet r = f.State.Rng;
        PlayerRngSet p = f.Player.PlayerRng;
        return new[]
        {
            r.UpFront.Counter, r.Shuffle.Counter, r.UnknownMapPoint.Counter, r.CombatCardGeneration.Counter, r.CombatPotionGeneration.Counter,
            r.CombatCardSelection.Counter, r.CombatEnergyCosts.Counter, r.CombatTargets.Counter, r.MonsterAi.Counter, r.Niche.Counter,
            r.CombatOrbGeneration.Counter, r.TreasureRoomRelics.Counter, p.Rewards.Counter, p.Shops.Counter, p.Transformations.Counter,
        };
    }

    static object Bag(RelicGrabBag bag)
    {
        SerializableRelicGrabBag s = bag.ToSerializable();
        return s.RelicIdLists.Select(kv => new object[] { kv.Key.ToString(), kv.Value.Select(id => _idx[id]).ToArray() }).ToArray();
    }

    // [rarity, count, first, last] per deque.
    static object BagFingerprint(RelicGrabBag bag)
    {
        SerializableRelicGrabBag s = bag.ToSerializable();
        return s.RelicIdLists.Select(kv => new object[] { kv.Key.ToString(), kv.Value.Count, kv.Value.Count > 0 ? _idx[kv.Value[0]] : -1, kv.Value.Count > 0 ? _idx[kv.Value[^1]] : -1 }).ToArray();
    }

    static List<string> SeedList(string prefix, int n)
    {
        var l = new List<string> { "ABCDEFGHJK", "7K2MPQ9XA4" };
        for (int i = 0; l.Count < n; i++) l.Add(prefix + i.ToString("D4"));
        return l;
    }

    // ------------------------------------------------------------------ run_setup.json

    static object Setup()
    {
        var blobs = new List<object>();
        var blobIndex = new Dictionary<string, int>();
        int Intern(object o)
        {
            string key = JsonSerializer.Serialize(o);
            if (!blobIndex.TryGetValue(key, out int i)) { i = blobs.Count; blobIndex[key] = i; blobs.Add(o); }
            return i;
        }
        var cases = new List<object>();
        var eventRngs = new List<object>();
        foreach (string seed in SeedList("RS", 40))
        {
            {
                // The Rng an event gets: `new Rng(player, eventId)` (Rng.cs, compiled verbatim) -> [Rng.Seed, first NextInt(1000000)] per event.
                Fresh f = NewRun(seed, "Ironclad", 0);
                eventRngs.Add(new Dictionary<string, object>
                {
                    ["seed"] = seed,
                    ["rngs"] = ModelDb.AllOf<EventModel>().Select(ev => { Rng r = new Rng(f.Player, ev.Id); return new long[] { r.Seed, r.NextInt(1000000) }; }).ToArray(),
                });
            }
            foreach (string character in Characters)
            {
                foreach (int asc in Ascensions)
                {
                    Fresh f = NewRun(seed, character, asc);
                    var acts = new List<object>();
                    foreach (ActModel act in f.State.Acts)
                    {
                        RoomSet rooms = act.Rooms;
                        acts.Add(new Dictionary<string, object>
                        {
                            ["act"] = act.ClassName,
                            ["shared_ancient_subset"] = (act.SharedAncientSubset ?? new List<AncientEventModel>()).Select(I).ToArray(),
                            ["events"] = rooms.events.Select(I).ToArray(),
                            ["normal"] = rooms.normalEncounters.Select(I).ToArray(),
                            ["elite"] = rooms.eliteEncounters.Select(I).ToArray(),
                            ["boss"] = I(rooms.Boss),
                            ["second_boss"] = IN(rooms.SecondBoss),
                            ["ancient"] = I(rooms.Ancient),
                        });
                    }
                    cases.Add(new Dictionary<string, object>
                    {
                        ["seed"] = seed, ["character"] = character, ["ascension"] = asc,
                        // Sections are interned: equal sections of different cases share one blob.
                        ["acts"] = Intern(acts),
                        ["shared_bag"] = Intern(Bag(f.State.SharedRelicGrabBag)),
                        ["player_bag"] = Intern(Bag(f.Player.RelicGrabBag)),
                        ["started_with_neow"] = f.State.ExtraFields.StartedWithNeow,
                        ["max_potions"] = f.Player.MaxPotionCount,
                        ["ascenders_bane"] = f.Player.Deck.Cards.Count,
                        ["counters"] = Counters(f),
                    });
                }
            }
        }
        return new Dictionary<string, object> { ["relics"] = _relicEntries, ["events"] = _eventEntries, ["encounters"] = _encounterEntries, ["blobs"] = blobs, ["cases"] = cases, ["event_rngs"] = eventRngs };
    }

    // ------------------------------------------------------------------ rolls.json

    // (act index, RoomType) of the combat rooms whose rewards are generated in the `rooms` script.
    static readonly (int act, RoomType room)[] RoomScript =
    {
        (0, RoomType.Monster), (0, RoomType.Monster), (0, RoomType.Elite), (0, RoomType.Monster), (0, RoomType.Monster), (0, RoomType.Elite), (0, RoomType.Boss),
        (1, RoomType.Monster), (1, RoomType.Elite), (1, RoomType.Monster), (1, RoomType.Monster), (1, RoomType.Elite), (1, RoomType.Monster), (1, RoomType.Boss),
        (2, RoomType.Monster), (2, RoomType.Elite), (2, RoomType.Monster), (2, RoomType.Elite), (2, RoomType.Monster), (2, RoomType.Monster),
    };

    // Relic pulls: [kind, rarity]. kind 0 = PullNextRelicFromFront(player, rarity); 1 = PullNextRelicFromFront(player);
    // 2 = PullNextRelicFromBack(player, rarity, r => r.IsAllowedInShops) (the merchant's filter); 3 = PullNextRelicFromBack(player).
    static List<(int kind, RelicRarity rarity)> RelicOpsMixed()
    {
        var ops = new List<(int, RelicRarity)>();
        var cycle = new (int, RelicRarity)[]
        {
            (0, RelicRarity.Common), (1, RelicRarity.None), (2, RelicRarity.Shop), (0, RelicRarity.Uncommon), (3, RelicRarity.None), (0, RelicRarity.Rare),
            (2, RelicRarity.Common), (1, RelicRarity.None), (2, RelicRarity.Rare), (0, RelicRarity.Shop), (2, RelicRarity.Uncommon), (1, RelicRarity.None),
        };
        for (int i = 0; i < 60; i++) ops.Add(cycle[i % cycle.Length]);
        return ops;
    }

    // Drains every rarity so the Shop -> Common -> Uncommon -> Rare fallthrough, the shop filter and the Circlet fallback all occur.
    static List<(int kind, RelicRarity rarity)> RelicOpsExhaust()
    {
        var ops = new List<(int, RelicRarity)>();
        for (int i = 0; i < 40; i++) ops.Add((2, RelicRarity.Shop));
        for (int i = 0; i < 45; i++) ops.Add((0, RelicRarity.Common));
        for (int i = 0; i < 50; i++) ops.Add((2, RelicRarity.Uncommon));
        for (int i = 0; i < 70; i++) ops.Add((0, RelicRarity.Rare));
        for (int i = 0; i < 15; i++) ops.Add((i % 2 == 0 ? 1 : 3, RelicRarity.None));
        return ops;
    }

    static object Ops(List<(int kind, RelicRarity rarity)> ops) => ops.Select(o => new object[] { o.kind, o.rarity.ToString() }).ToArray();

    static object Rolls()
    {
        var cases = new List<object>();
        foreach (string seed in SeedList("RL", 16))
        {
            foreach (string character in Characters)
            {
                foreach (int asc in Ascensions)
                {
                    var c = new Dictionary<string, object> { ["seed"] = seed, ["character"] = character, ["ascension"] = asc };
                    // Scripts whose code path does not read the ascension level only run for some of the levels (file size).
                    c["unknown"] = Unknown(NewRun(seed, character, asc), 0);
                    if (asc == 0 || asc == 3) c["unknown_shop_blacklist"] = Unknown(NewRun(seed, character, asc), 1);
                    if (asc == 6 || asc == 10) c["unknown_mixed"] = Unknown(NewRun(seed, character, asc), 2);
                    c["rooms"] = Rooms(NewRun(seed, character, asc));
                    c["card_factory"] = CardFactoryScript(NewRun(seed, character, asc));
                    if (asc == 0 || asc == 10) c["relics"] = Relics(NewRun(seed, character, asc), RelicOpsMixed(), 0);
                    if (asc == 0) c["relics_exhaust"] = Relics(NewRun(seed, character, asc), RelicOpsExhaust(), 0);
                    if (asc == 3 || asc == 6) c["relics_late"] = Relics(NewRun(seed, character, asc), RelicOpsMixed(), 41);
                    if (asc == 0 || asc == 10) c["potions"] = Potions(NewRun(seed, character, asc));
                    c["shops"] = Shops(NewRun(seed, character, asc));
                    if (asc == 0 || asc == 6) c["transforms"] = Transforms(NewRun(seed, character, asc));
                    if (asc == 0 || asc == 10)
                    {
                        c["shop_restock_cards"] = ShopRestock(NewRun(seed, character, asc), RestockCardsScript);
                        c["shop_restock_potions"] = ShopRestock(NewRun(seed, character, asc), RestockPotionsScript);
                    }
                    if (asc == 0) c["treasure"] = Treasure(NewRun(seed, character, asc));
                    if (asc == 0) c["combat_cards"] = CombatCards(NewRun(seed, character, asc));
                    cases.Add(c);
                }
            }
        }
        return new Dictionary<string, object>
        {
            ["cards"] = _cardEntries, ["relics"] = _relicEntries, ["potions"] = _potionEntries,
            ["card_factory_script"] = _cardFactoryScript,
            ["room_script"] = RoomScript.Select(r => new[] { r.act, (int)r.room }).ToArray(),
            ["relic_ops_mixed"] = Ops(RelicOpsMixed()),
            ["relic_ops_exhaust"] = Ops(RelicOpsExhaust()),
            ["restock_cards_script"] = RestockCardsScript.Select(r => new object[] { r.row, r.slot }).ToArray(),
            ["restock_potions_script"] = RestockPotionsScript.Select(r => new object[] { r.row, r.slot }).ToArray(),
            ["cases"] = cases,
        };
    }

    // 40 `UnknownMapPointOdds.Roll(blacklist, runState)`. mode 0: no blacklist; 1: [Shop] every time; 2: [Shop] on every third roll.
    static object Unknown(Fresh f, int mode)
    {
        UnknownMapPointOdds odds = f.State.Odds.UnknownMapPoint;
        var rolls = new List<int>();
        for (int i = 0; i < 40; i++)
        {
            bool shop = mode == 1 || (mode == 2 && i % 3 == 0);
            IEnumerable<RoomType> blacklist = shop ? new[] { RoomType.Shop } : Array.Empty<RoomType>();
            rolls.Add((int)odds.Roll(blacklist, f.State));
        }
        return new Dictionary<string, object>
        {
            ["rolls"] = rolls,
            ["odds"] = new[] { F(odds.MonsterOdds), F(odds.EliteOdds), F(odds.TreasureOdds), F(odds.ShopOdds) },
            ["counters"] = Counters(f),
        };
    }

    static long NI(AbstractModel m) => m == null ? -1 : _idx[m.Id];
    // Flat [card, upgradeLevel, card, upgradeLevel, ...].
    static IEnumerable<long> Cards(IEnumerable<CardCreationResult> cards) => cards.SelectMany(r => new long[] { I(r.Card), r.Card.CurrentUpgradeLevel });

    // End-of-combat rewards of a series of rooms.
    //
    // Each step is `new RewardsSet(player).WithRewardsFromRoom(room)` + `GenerateWithoutOffering()` for a CombatRoom with
    // GoldProportion 1 whose encounter does not override the gold range. RewardsSet / the Reward classes are UI-bound, so the
    // statements below are copied from:
    //   RewardsSet.GenerateRewardsFor (the `switch (room.RoomType)` arms) and RollForPotionAndAddTo,
    //   RewardsSet.GenerateWithoutOffering (`foreach (Reward reward in Rewards) reward.Populate()` in list order),
    //   GoldReward.Populate, PotionReward.Populate, CardReward.Populate, RelicReward.Populate.
    // Everything they call (odds, factories, grab bag) is original code.
    static object Rooms(Fresh f)
    {
        Player player = f.Player;
        var steps = new List<object>();
        foreach (var (act, roomType) in RoomScript)
        {
            f.State.CurrentActIndex = act;
            EncounterModel encounter = f.State.Act.AllEncounters.First((EncounterModel e) => e.RoomType == roomType);
            float goldProportion = 1f;
            // GenerateRewardsFor
            int goldMin, goldMax;
            bool hasGold = true, hasRelic = false;
            switch (roomType)
            {
            case RoomType.Monster:
                hasGold = goldProportion > 0f;
                goldMin = (int)Math.Round((float)encounter.MinGoldReward * goldProportion);
                goldMax = (int)Math.Round((float)encounter.MaxGoldReward * goldProportion);
                break;
            case RoomType.Elite:
                goldMin = encounter.MinGoldReward; goldMax = encounter.MaxGoldReward;
                hasRelic = true;
                break;
            default: // Boss
                goldMin = encounter.MinGoldReward; goldMax = encounter.MaxGoldReward;
                break;
            }
            // RollForPotionAndAddTo(list, player, room.RoomType)
            bool hasPotion = player.PlayerOdds.PotionReward.Roll(player, RunManager.Instance.AscensionManager, roomType);
            CardCreationOptions options = CardCreationOptions.ForRoom(player, roomType);
            // GenerateWithoutOffering: Populate() in list order (gold, potion, cards, relic).
            int gold = -1;
            if (hasGold)
            {
                Rng rng = player.PlayerRng.Rewards;
                gold = rng.NextInt(goldMin, goldMax + 1);
            }
            PotionModel potion = null;
            if (hasPotion)
            {
                Rng rng = player.PlayerRng.Rewards;
                potion = PotionFactory.CreateRandomPotionOutOfCombat(player, rng).ToMutable();
            }
            List<CardCreationResult> cards = CardFactory.CreateForReward(player, 3, options.WithFlags(CardCreationFlags.IsCardReward)).ToList();
            RelicModel relic = null;
            if (hasRelic)
            {
                relic = RelicFactory.PullNextRelicFromFront(player).ToMutable();
            }
            // [gold (-1: none), potion (-1: none), relic (-1: none), rarity offset bits, potion odds bits, cards...]
            steps.Add(new long[] { gold, NI(potion), NI(relic), F(player.PlayerOdds.CardRarity.CurrentValue), F(player.PlayerOdds.PotionReward.CurrentValue) }.Concat(Cards(cards)).ToArray());
        }
        return new Dictionary<string, object> { ["steps"] = steps, ["counters"] = Counters(f) };
    }

    // `CardFactory.CreateForReward` with the non-room option sets, per act (the Rust test mirrors the kinds by name).
    static object CardFactoryScript(Fresh f)
    {
        Player player = f.Player;
        CardPoolModel pool = player.Character.CardPool;
        var steps = new List<object>();
        var script = new List<object>();
        void Step(string kind, int count, CardCreationOptions options)
        {
            List<CardCreationResult> cards = CardFactory.CreateForReward(player, count, options).ToList();
            script.Add(new object[] { kind, f.State.CurrentActIndex, count });
            // [rarity offset bits, cards...]
            steps.Add(new long[] { F(player.PlayerOdds.CardRarity.CurrentValue) }.Concat(Cards(cards)).ToArray());
        }
        for (int act = 0; act < 3; act++)
        {
            f.State.CurrentActIndex = act;
            Step("default_pool", 3, CardCreationOptions.ForNonCombatWithDefaultOdds(new[] { pool }));
            Step("uniform_colorless", 3, CardCreationOptions.ForNonCombatWithUniformOdds(new CardPoolModel[] { ModelDb.CardPool<ColorlessCardPool>() }));
            Step("room_shop", 3, CardCreationOptions.ForRoom(player, RoomType.Shop));
            Step("pool_skills", 4, new CardCreationOptions(new[] { pool }, CardCreationSource.Other, CardRarityOddsType.RegularEncounter, (CardModel c) => c.Type == CardType.Skill));
            Step("custom_attacks_forced", 5, new CardCreationOptions(pool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).Where((CardModel c) => c.Type == CardType.Attack).ToList(), CardCreationSource.Other, CardRarityOddsType.EliteEncounter).WithFlags(CardCreationFlags.ForceRarityOddsChange));
            Step("room_elite", 3, CardCreationOptions.ForRoom(player, RoomType.Elite));
            Step("default_pool_colorless_both", 3, CardCreationOptions.ForNonCombatWithDefaultOdds(new CardPoolModel[] { pool, ModelDb.CardPool<ColorlessCardPool>() }));
        }
        _cardFactoryScript = script;
        return new Dictionary<string, object> { ["steps"] = steps, ["counters"] = Counters(f) };
    }
    static List<object> _cardFactoryScript;

    // Relic pulls through RelicFactory. `floors` > 0 first records that many visited map points (TotalFloor), which is what
    // `RelicModel.IsBeforeAct3TreasureChest` reads.
    static object Relics(Fresh f, List<(int kind, RelicRarity rarity)> ops, int floors)
    {
        Player player = f.Player;
        if (floors > 0)
        {
            f.State.History.Add(new List<MapPointHistoryEntry>());
            for (int i = 0; i < floors; i++) f.State.History[0].Add(new MapPointHistoryEntry { MapPointType = MapPointType.Monster });
        }
        var pulls = new List<int>();
        foreach (var (kind, rarity) in ops)
        {
            RelicModel relic = kind switch
            {
                0 => RelicFactory.PullNextRelicFromFront(player, rarity),
                1 => RelicFactory.PullNextRelicFromFront(player),
                2 => RelicFactory.PullNextRelicFromBack(player, rarity, (RelicModel r) => r.IsAllowedInShops),
                _ => RelicFactory.PullNextRelicFromBack(player),
            };
            pulls.Add(I(relic));
        }
        return new Dictionary<string, object>
        {
            ["floors"] = floors, ["pulls"] = pulls,
            ["player_bag"] = BagFingerprint(player.RelicGrabBag), ["shared_bag"] = BagFingerprint(f.State.SharedRelicGrabBag),
            ["counters"] = Counters(f),
        };
    }

    static object Potions(Fresh f)
    {
        Player player = f.Player;
        var rewards = new List<int>();
        for (int i = 0; i < 30; i++) rewards.Add(I(PotionFactory.CreateRandomPotionOutOfCombat(player, player.PlayerRng.Rewards)));
        var shops = new List<int[]>();
        for (int i = 0; i < 6; i++) shops.Add(PotionFactory.CreateRandomPotionsOutOfCombat(player, 3, player.PlayerRng.Shops).Select(I).ToArray());
        var combat = new List<int>();
        for (int i = 0; i < 20; i++) combat.Add(I(PotionFactory.CreateRandomPotionInCombat(player, f.State.Rng.CombatPotionGeneration)));
        // A blacklist, as events pass one.
        var blacklisted = new List<int>();
        List<PotionModel> blacklist = PotionFactory.GetPotionOptions(player, Array.Empty<PotionModel>()).Where((PotionModel p, int i) => i % 3 == 0).ToList();
        for (int i = 0; i < 10; i++) blacklisted.Add(I(PotionFactory.CreateRandomPotionOutOfCombat(player, f.State.Rng.Niche, blacklist)));
        return new Dictionary<string, object>
        {
            ["rewards"] = rewards, ["shops"] = shops, ["combat"] = combat, ["blacklist"] = blacklist.Select(I).ToArray(), ["blacklisted"] = blacklisted,
            ["counters"] = Counters(f),
        };
    }

    // Three complete merchant inventories in a row (acts 0, 1, 2; 0, 1, 2 card removals already used).
    static object Shops(Fresh f)
    {
        Player player = f.Player;
        var shops = new List<object>();
        for (int n = 0; n < 3; n++)
        {
            f.State.CurrentActIndex = n;
            player.ExtraFields.CardShopRemovalsUsed = n;
            f.State.CurrentRoom = new MerchantRoom();
            MerchantInventory inv = MerchantInventory.CreateForNormalMerchant(player);
            object CardEntries(IEnumerable<MerchantCardEntry> es) => es.Select(e => new[] { I(e.CreationResult.Card), e.CreationResult.Card.CurrentUpgradeLevel, e.Cost, e.IsOnSale ? 1 : 0 }).ToArray();
            shops.Add(new Dictionary<string, object>
            {
                ["character_cards"] = CardEntries(inv.CharacterCardEntries),
                ["colorless_cards"] = CardEntries(inv.ColorlessCardEntries),
                ["relics"] = inv.RelicEntries.Select(e => new[] { I(e.Model), e.Cost }).ToArray(),
                ["potions"] = inv.PotionEntries.Select(e => new[] { I(e.Model), e.Cost }).ToArray(),
                ["removal"] = inv.CardRemovalEntry.Cost,
            });
            f.State.CurrentRoom = null;
        }
        return new Dictionary<string, object> { ["shops"] = shops, ["counters"] = Counters(f) };
    }

    // ------------------------------------------------------------------ extra scripts

    // Card transformation: `CardFactory.CreateRandomCardForTransform` (default options, and the explicit-options overload)
    // with the player's Transformations rng, for originals of every kind (character cards incl. basics, colorless, curse,
    // status, event, quest, token).
    static object Transforms(Fresh f)
    {
        Player player = f.Player;
        Rng rng = player.PlayerRng.Transformations;
        var originals = new List<CardModel>();
        CardModel[] own = player.Character.CardPool.AllCards.ToArray();
        for (int i = 0; i < own.Length; i += 8) originals.Add(own[i]);
        CardModel[] colorless = ModelDb.CardPool<ColorlessCardPool>().AllCards.ToArray();
        originals.Add(colorless[0]); originals.Add(colorless[9]); originals.Add(colorless[20]);
        foreach (CardPoolModel pool in ModelDb.AllSharedCardPools)
        {
            if (!(pool is ColorlessCardPool)) originals.Add(pool.AllCards.First());
        }
        var steps = new List<int[]>();
        for (int i = 0; i < originals.Count; i++)
        {
            CardModel original = f.State.CreateCard(originals[i], player);
            bool isInCombat = i % 4 == 3;
            CardModel result = CardFactory.CreateRandomCardForTransform(original, isInCombat, rng);
            // [original, isInCombat, result]
            steps.Add(new[] { I(original), isInCombat ? 1 : 0, I(result) });
        }
        // The overload with explicit options (here: the unlocked colorless cards).
        var withOptions = new List<int[]>();
        List<CardModel> options = ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).ToList();
        for (int i = 0; i < 6; i++)
        {
            CardModel original = f.State.CreateCard(i < 3 ? own[i * 5] : colorless[i * 3], player);
            bool isInCombat = i % 2 == 1;
            CardModel result = CardFactory.CreateRandomCardForTransform(original, options, isInCombat, rng);
            withOptions.Add(new[] { I(original), isInCombat ? 1 : 0, I(result) });
        }
        return new Dictionary<string, object> { ["steps"] = steps, ["with_colorless_options"] = withOptions, ["counters"] = Counters(f) };
    }

    // (row, slot) of the entries bought in the `shop_restock_*` scripts: row 0 = character cards, 1 = colorless cards, 2 = potions.
    static readonly (int row, int slot)[] RestockCardsScript = { (0, 0), (1, 1), (0, 3), (0, 0), (0, 4), (1, 0), (0, 1), (0, 2), (0, 0) };
    static readonly (int row, int slot)[] RestockPotionsScript = { (2, 0), (2, 2), (2, 0), (2, 1), (2, 2), (2, 2), (2, 1) };

    static IEnumerable<long> InventoryDump(MerchantInventory inv)
    {
        var l = new List<long>();
        foreach (MerchantCardEntry e in inv.CardEntries) l.AddRange(new long[] { I(e.CreationResult.Card), e.CreationResult.Card.CurrentUpgradeLevel, e.Cost, e.IsOnSale ? 1 : 0 });
        foreach (MerchantRelicEntry e in inv.RelicEntries) l.AddRange(new long[] { I(e.Model), e.Cost });
        foreach (MerchantPotionEntry e in inv.PotionEntries) l.AddRange(new long[] { I(e.Model), e.Cost });
        l.Add(inv.CardRemovalEntry.Cost);
        return l;
    }

    // A merchant inventory in act 2 with The Courier's two hooks active (see Hook.CourierOwned): discounted prices, and every
    // bought card / potion entry restocks (`MerchantEntry.OnTryPurchaseWrapper(inventory, ignoreCost: true)` ->
    // `RestockAfterPurchase`). Dumps are flat: 7 cards x [card, upgrade, Cost, onSale], 3 relics x [relic, Cost],
    // 3 potions x [potion, Cost], removal Cost.
    static object ShopRestock(Fresh f, (int row, int slot)[] script)
    {
        Player player = f.Player;
        MegaCrit.Sts2.Core.Hooks.Hook.CourierOwned = true;
        f.State.CurrentActIndex = 1;
        f.State.CurrentRoom = new MerchantRoom();
        MerchantInventory inv = MerchantInventory.CreateForNormalMerchant(player);
        // The first dump is complete; each later one lists only what changed since the previous dump, as [index, value, ...].
        long[] prev = InventoryDump(inv).ToArray();
        var dumps = new List<object> { prev };
        foreach (var (row, slot) in script)
        {
            MerchantEntry entry = row switch { 0 => inv.CharacterCardEntries[slot], 1 => inv.ColorlessCardEntries[slot], _ => inv.PotionEntries[slot] };
            bool ok = entry.OnTryPurchaseWrapper(inv, ignoreCost: true).GetAwaiter().GetResult();
            if (!ok) throw new InvalidOperationException("purchase failed");
            long[] cur = InventoryDump(inv).ToArray();
            var diff = new List<long>();
            for (int i = 0; i < cur.Length; i++) if (cur[i] != prev[i]) { diff.Add(i); diff.Add(cur[i]); }
            dumps.Add(diff);
            prev = cur;
        }
        MegaCrit.Sts2.Core.Hooks.Hook.CourierOwned = false;
        f.State.CurrentRoom = null;
        return new Dictionary<string, object> { ["dumps"] = dumps, ["counters"] = Counters(f) };
    }

    // Treasure room relics in singleplayer, from TreasureRoomRelicSynchronizer.BeginRelicPicking:
    //   RelicRarity rarity = RelicFactory.RollRarity(_rng);   (_rng = State.Rng.TreasureRoomRelics)
    //   RelicModel item = ... _sharedGrabBag.PullFromFront(rarity, runState) ?? RelicFactory.FallbackRelic;
    // 70 chests, then 45 fixed Common pulls: the shared bag is `new RelicGrabBag(refreshAllowed: true)`, so emptied rarities refill.
    static object Treasure(Fresh f)
    {
        RelicGrabBag shared = f.State.SharedRelicGrabBag;
        var pulls = new List<int>();
        for (int i = 0; i < 70; i++)
        {
            RelicRarity rarity = RelicFactory.RollRarity(f.State.Rng.TreasureRoomRelics);
            RelicModel item = shared.PullFromFront(rarity, f.State) ?? RelicFactory.FallbackRelic;
            pulls.Add(I(item));
        }
        for (int i = 0; i < 45; i++)
        {
            RelicModel item = shared.PullFromFront(RelicRarity.Common, f.State) ?? RelicFactory.FallbackRelic;
            pulls.Add(I(item));
        }
        return new Dictionary<string, object>
        {
            ["pulls"] = pulls, ["shared_bag"] = BagFingerprint(shared), ["player_bag"] = BagFingerprint(f.Player.RelicGrabBag), ["counters"] = Counters(f),
        };
    }

    // In-combat card generation (Attack Potion, Discovery, Calamity, ...): `CardFactory.GetDistinctForCombat` and
    // `CardFactory.GetForCombat` on the run's CombatCardGeneration rng. Steps are [kind, count, cards...]:
    // kind 0..4 = GetDistinctForCombat over (0) the character pool, (1) its attacks, (2) its skills, (3) its powers,
    // (4) the colorless pool; kind 5 = GetForCombat over the character pool, 6 = GetForCombat over the colorless pool.
    static object CombatCards(Fresh f)
    {
        Player player = f.Player;
        Rng rng = f.State.Rng.CombatCardGeneration;
        List<CardModel> own = player.Character.CardPool.GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).ToList();
        List<CardModel> colorless = ModelDb.CardPool<ColorlessCardPool>().GetUnlockedCards(player.UnlockState, player.RunState.CardMultiplayerConstraint).ToList();
        var steps = new List<int[]>();
        void Step(int kind, int count)
        {
            IEnumerable<CardModel> cards = kind switch
            {
                0 => CardFactory.GetDistinctForCombat(player, own, count, rng),
                1 => CardFactory.GetDistinctForCombat(player, own.Where((CardModel c) => c.Type == CardType.Attack), count, rng),
                2 => CardFactory.GetDistinctForCombat(player, own.Where((CardModel c) => c.Type == CardType.Skill), count, rng),
                3 => CardFactory.GetDistinctForCombat(player, own.Where((CardModel c) => c.Type == CardType.Power), count, rng),
                4 => CardFactory.GetDistinctForCombat(player, colorless, count, rng),
                5 => CardFactory.GetForCombat(player, own, count, rng),
                _ => CardFactory.GetForCombat(player, colorless, count, rng),
            };
            steps.Add(new[] { kind, count }.Concat(cards.Select(I)).ToArray());
        }
        for (int round = 0; round < 2; round++)
        {
            Step(0, 3); Step(1, 3); Step(2, 3); Step(3, 3); Step(4, 3); Step(5, 5); Step(6, 2); Step(0, 1); Step(4, 1);
        }
        return new Dictionary<string, object> { ["steps"] = steps, ["counters"] = Counters(f) };
    }
}
