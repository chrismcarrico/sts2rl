// Stubs for the model / run / player layer, so that the original run-layer sources (factories, grab
// bags, odds, merchant inventory, RoomSet, rng sets) compile VERBATIM against them.
//
// Rules followed here:
//   * data (rarity, type, pool order, ...) comes from ModelData.g.cs (tools/gen_oracle_stubs.py);
//   * where a member of an original class is needed and the original file cannot be compiled (engine /
//     UI dependencies), ONLY that member's body is copied verbatim, with a comment naming the file and member;
//   * Hook.* behave as "no listeners"; everything is unlocked (UnlockState.all).
using System;
using System.Collections;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using MegaCrit.Sts2.Core.Entities.Ascension;
using MegaCrit.Sts2.Core.Entities.Cards;
using MegaCrit.Sts2.Core.Entities.Encounters;
using MegaCrit.Sts2.Core.Entities.Merchant;
using MegaCrit.Sts2.Core.Entities.Players;
using MegaCrit.Sts2.Core.Entities.Potions;
using MegaCrit.Sts2.Core.Entities.Relics;
using MegaCrit.Sts2.Core.Extensions;
using MegaCrit.Sts2.Core.Helpers;
using MegaCrit.Sts2.Core.Logging;
using MegaCrit.Sts2.Core.Map;
using MegaCrit.Sts2.Core.Models;
using MegaCrit.Sts2.Core.Models.CardPools;
using MegaCrit.Sts2.Core.Models.Characters;
using MegaCrit.Sts2.Core.Models.Events;
using MegaCrit.Sts2.Core.Models.PotionPools;
using MegaCrit.Sts2.Core.Models.RelicPools;
using MegaCrit.Sts2.Core.Odds;
using MegaCrit.Sts2.Core.Random;
using MegaCrit.Sts2.Core.Rooms;
using MegaCrit.Sts2.Core.Runs;
using MegaCrit.Sts2.Core.Runs.History;
using MegaCrit.Sts2.Core.Saves;
using MegaCrit.Sts2.Core.TestSupport;
using MegaCrit.Sts2.Core.Timeline.Epochs;
using MegaCrit.Sts2.Core.Unlocks;

// Compiler-generated collection wrappers the decompiler left in the sources.
public sealed class _003C_003Ez__ReadOnlySingleElementList<T> : IReadOnlyList<T>
{
    private readonly T _item;
    public _003C_003Ez__ReadOnlySingleElementList(T item) { _item = item; }
    public int Count => 1;
    public T this[int index] => index == 0 ? _item : throw new IndexOutOfRangeException();
    public IEnumerator<T> GetEnumerator() { yield return _item; }
    IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
}

public enum RelicAllowedKind { Always, BeforeAct3TreasureChest, SingleplayerOnly, MultiplayerOnly, LastingCandy }

namespace MegaCrit.Sts2.Core.Logging
{
    public static class Log
    {
        public static void Info(string s) { }
        public static void Warn(string s) { }
    }
}
namespace MegaCrit.Sts2.Core.Localization
{
    public class LocString { public LocString(string table, string key) { } }
}
namespace MegaCrit.Sts2.Core.TestSupport
{
    // TestMode.cs: IsOn / IsOff only.
    public static class TestMode
    {
        public static bool IsOn { get; set; }
        public static bool IsOff => !IsOn;
    }
    // No overrides are ever injected outside the game's own tests.
    public static class TestRngInjector
    {
        public static RelicModel ConsumeRelicOverride() => null;
        public static RelicRarity? GetRelicRarityOverride() => null;
        public static List<CardModel> ConsumeCombatCardGenerationOverride() => null;
    }
}
namespace MegaCrit.Sts2.Core.Helpers
{
    public static class TaskHelper { public static void RunSafely(Task t) { } }

    public static class AscensionHelper
    {
        // Used by the map goldens: sets the level RunManager.Instance reports.
        // AscensionHelper.cs: PovertyAscensionGoldMultiplier, verbatim.
        public static double PovertyAscensionGoldMultiplier => 0.75;

        public static int Level { set { RunManager.Instance.AscensionManager = new AscensionManager(value); RunManager.Instance.ForceInProgress = true; } }

        // AscensionHelper.cs: GetValueIfAscension (int / float / decimal) and HasAscension, verbatim.
        public static int GetValueIfAscension(AscensionLevel level, int ascensionValue, int fallbackValue)
        {
            if (!RunManager.Instance.HasAscension(level))
            {
                return fallbackValue;
            }
            return ascensionValue;
        }

        public static float GetValueIfAscension(AscensionLevel level, float ascensionValue, float fallbackValue)
        {
            if (!RunManager.Instance.HasAscension(level))
            {
                return fallbackValue;
            }
            return ascensionValue;
        }

        public static decimal GetValueIfAscension(AscensionLevel level, decimal ascensionValue, decimal fallbackValue)
        {
            if (!RunManager.Instance.HasAscension(level))
            {
                return fallbackValue;
            }
            return ascensionValue;
        }

        public static bool HasAscension(AscensionLevel level)
        {
            return RunManager.Instance.HasAscension(level);
        }
    }
}
namespace MegaCrit.Sts2.Core.Saves.Runs
{
    public class SerializableRunRngSet { public string Seed; public Dictionary<MegaCrit.Sts2.Core.Entities.Rngs.RunRngType, int> Counters = new(); }
    public class SerializablePlayerOddsSet { public float CardRarityOddsValue; public float PotionRewardOddsValue; }
    public class SerializableRunOddsSet { public float UnknownMapPointMonsterOddsValue, UnknownMapPointEliteOddsValue, UnknownMapPointTreasureOddsValue, UnknownMapPointShopOddsValue; }
    public class SerializableRelicGrabBag { public Dictionary<RelicRarity, List<ModelId>> RelicIdLists = new(); }
    public class SerializableRoomSet
    {
        public List<ModelId> EventIds; public int EventsVisited; public List<ModelId> NormalEncounterIds; public int NormalEncountersVisited;
        public List<ModelId> EliteEncounterIds; public int EliteEncountersVisited; public int BossEncountersVisited; public ModelId BossId, SecondBossId, AncientId;
    }
}
namespace MegaCrit.Sts2.Core.Saves
{
    public class SerializablePlayerRngSet { public uint Seed; public Dictionary<MegaCrit.Sts2.Core.Entities.Rngs.PlayerRngType, int> Counters = new(); }
    public class ProgressState { public HashSet<ModelId> DiscoveredActs = new(); }
    public class SaveManager
    {
        public static SaveManager Instance { get; } = new SaveManager();
        // Everything is unlocked / discovered.
        public ProgressState Progress { get; } = new ProgressState { DiscoveredActs = ModelDb.Acts.Select(a => a.Id).ToHashSet() };
        public void MarkRelicAsSeen(RelicModel r) { }
        public void MarkPotionAsSeen(PotionModel p) { }
    }
    public static class SaveUtil
    {
        public static EventModel EventOrDeprecated(ModelId id) => ModelDb.GetById<EventModel>(id);
        public static EncounterModel EncounterOrDeprecated(ModelId id) => ModelDb.GetById<EncounterModel>(id);
        public static AncientEventModel AncientEventOrDeprecated(ModelId id) => ModelDb.GetById<AncientEventModel>(id);
    }
}
namespace MegaCrit.Sts2.Core.Runs.History
{
    public class PlayerMapPointHistoryEntry { public List<ModelId> BoughtColorless = new(), BoughtRelics = new(), BoughtPotions = new(); }
    public class MapPointHistoryEntry
    {
        public MapPointType MapPointType;
        public PlayerMapPointHistoryEntry GetEntry(ulong netId) => new PlayerMapPointHistoryEntry();
    }
}
namespace MegaCrit.Sts2.Core.Timeline.Epochs
{
    public class EpochModel { }
    public class NeowEpoch : EpochModel { }
    public class OrobasEpoch : EpochModel { }
    public class DarvEpoch : EpochModel { }
    public class UnderdocksEpoch : EpochModel { }
    // The Events lists are only read when the epoch is NOT revealed, which never happens here.
    public class Event1Epoch : EpochModel { public static EventModel[] Events => throw new NotSupportedException(); }
    public class Event2Epoch : EpochModel { public static EventModel[] Events => throw new NotSupportedException(); }
    public class Event3Epoch : EpochModel { public static EventModel[] Events => throw new NotSupportedException(); }
}
namespace MegaCrit.Sts2.Core.Unlocks
{
    // Stand-in for UnlockState.all: every epoch revealed, every encounter seen, NumberOfRuns = 999999999
    // (the constructor arguments of `UnlockState.all` in UnlockState.cs).
    public class UnlockState
    {
        public static readonly UnlockState all = new UnlockState();
        public int NumberOfRuns => 999999999;
        public bool IsEpochRevealed<T>() where T : EpochModel => true;
        public bool HasSeenEncounter(EncounterModel encounter) => true;

        // UnlockState.cs: SharedAncients, verbatim.
        public IEnumerable<AncientEventModel> SharedAncients
        {
            get
            {
                List<AncientEventModel> list = ModelDb.AllSharedAncients.ToList();
                if (!IsEpochRevealed<DarvEpoch>())
                {
                    list.Remove(ModelDb.AncientEvent<Darv>());
                }
                return list;
            }
        }
    }
}
namespace MegaCrit.Sts2.Core.Hooks
{
    // Every hook with no listeners: `foreach (item in runState.IterateHookListeners(null))` over nothing.
    public static class Hook
    {
        public static bool ShouldForcePotionReward(IRunState runState, Player player, RoomType roomType) => false;
        public static IReadOnlySet<RoomType> ModifyUnknownMapPointRoomTypes(IRunState runState, IReadOnlySet<RoomType> roomTypes) => roomTypes;
        public static float ModifyOddsIncreaseForUnrolledRoomType(IRunState runState, RoomType roomType, float oddsIncrease) => oddsIncrease;
        public static IEnumerable<CardModel> ModifyMerchantCardPool(IRunState runState, Player player, IEnumerable<CardModel> options) => options;
        public static CardRarity ModifyMerchantCardRarity(IRunState runState, Player player, CardRarity rarity) => rarity;
        public static void ModifyMerchantCardCreationResults(IRunState runState, Player player, List<CardCreationResult> cards) { }
        // The one exception to "no listeners": when set, the two merchant hooks behave as if the player owned
        // The Courier. Bodies from TheCourier.cs (ModifyMerchantPrice with its `Discount` var of 20m, ShouldRefillMerchantEntry).
        public static bool CourierOwned;
        public static decimal ModifyMerchantPrice(IRunState runState, Player player, MerchantEntry entry, decimal result)
        {
            if (CourierOwned)
            {
                decimal originalPrice = result;
                result = originalPrice * (1m - 20m / 100m);
            }
            return result;
        }
        public static bool ShouldRefillMerchantEntry(IRunState runState, MerchantEntry entry, Player player) => CourierOwned;
        public static Task AfterItemPurchased(IRunState runState, Player player, MerchantEntry entry, int goldSpent) => Task.CompletedTask;
        public static CardCreationOptions ModifyCardRewardCreationOptions(IRunState runState, Player player, CardCreationOptions options) => options;
        public static decimal ModifyCardRewardUpgradeOdds(IRunState runState, Player player, CardModel card, decimal odds) => odds;
        public static bool TryModifyCardRewardOptions(IRunState runState, Player player, List<CardCreationResult> cardRewardOptions, CardCreationOptions creationOptions, out List<AbstractModel> modifiers)
        {
            modifiers = new List<AbstractModel>();
            return false;
        }
        public static Task AfterModifyingCardRewardOptions(IRunState runState, IEnumerable<AbstractModel> modifiers) => Task.CompletedTask;
    }
}
namespace MegaCrit.Sts2.Core.Commands
{
    public class CardPileAddResult { public bool success = true; }
    public static class CardCmd
    {
        // CardCmd.Upgrade(card): outside combat and outside the deck this is `card.UpgradeInternal()` for an upgradable card.
        public static void Upgrade(CardModel card) { if (card.IsUpgradable) card.CurrentUpgradeLevel++; }
    }
    public static class CardPileCmd { public static Task<CardPileAddResult> Add(CardModel card, PileType pile) => Task.FromResult(new CardPileAddResult()); }
    public static class PlayerCmd { public static Task LoseGold(decimal amount, Player player, MegaCrit.Sts2.Core.Entities.Gold.GoldLossType type) => Task.CompletedTask; }
    public static class RelicCmd { public static Task Obtain(RelicModel relic, Player player) => Task.CompletedTask; }
    public static class PotionCmd { public static Task<PotionProcureResult> TryToProcure(PotionModel potion, Player player) => Task.FromResult(new PotionProcureResult { success = true, potion = potion }); }
}
namespace MegaCrit.Sts2.Core.Nodes
{
    public class NMerchantInventoryStub { public void OnCardRemovalUsed() { } }
    public class NMerchantRoomStub { public NMerchantInventoryStub Inventory = new(); }
    public class NRun { public static NRun Instance => null; public NMerchantRoomStub MerchantRoom => null; }
}
namespace MegaCrit.Sts2.Core.Rooms
{
    public class AbstractRoom { }
    public class MerchantRoom : AbstractRoom { }
}
namespace MegaCrit.Sts2.Core.Models.CardPools { public class ColorlessCardPool : CardPoolModel { } }
namespace MegaCrit.Sts2.Core.Models.RelicPools { public class SharedRelicPool : RelicPoolModel { } }
namespace MegaCrit.Sts2.Core.Models.PotionPools { public class SharedPotionPool : PotionPoolModel { } }
namespace MegaCrit.Sts2.Core.Models.Characters
{
    public class Deprived : CharacterModel { }
    public class Ironclad : CharacterModel { }
}
namespace MegaCrit.Sts2.Core.Models.Relics { public class Circlet : RelicModel { } }
namespace MegaCrit.Sts2.Core.Models.Cards { public class AscendersBane : CardModel { } }
namespace MegaCrit.Sts2.Core.Models.Encounters { public class DeprecatedEncounter : EncounterModel { } }
namespace MegaCrit.Sts2.Core.Models.Events
{
    public class DeprecatedEvent : EventModel { }
    public class Darv : AncientEventModel { }
    public class Neow : AncientEventModel { }
    public class Orobas : AncientEventModel { }
}

namespace MegaCrit.Sts2.Core.Models
{
    public class AbstractModel
    {
        public ModelId Id;
        public bool IsMutable;
        public string ClassName;
        // AbstractModel.cs: AssertMutable / AssertCanonical (exception types simplified).
        public void AssertMutable() { if (!IsMutable) throw new InvalidOperationException("canonical model: " + Id); }
        public void AssertCanonical() { if (IsMutable) throw new InvalidOperationException("mutable model: " + Id); }
        public override string ToString() => Id.ToString();
    }

    public class CardModel : AbstractModel
    {
        public CardType Type;
        public CardRarity Rarity;
        public CardMultiplayerConstraint MultiplayerConstraint;
        public int MaxUpgradeLevel;
        public int CurrentUpgradeLevel;
        public bool CanBeGeneratedInCombat;
        public Player Owner;
        public int FloorAddedToDeck;
        public bool HasBeenRemovedFromState => false;
        private CardModel _canonicalInstance;
        private CardPoolModel _pool;
        public CardModel CanonicalInstance => IsMutable ? _canonicalInstance : this;
        public IRunState RunState => Owner.RunState;
        public IRunState CardScope => Owner.RunState;
        public bool IsUpgraded => CurrentUpgradeLevel > 0;

        // CardModel.cs: IsUpgradable, verbatim.
        public bool IsUpgradable
        {
            get
            {
                if (CurrentUpgradeLevel >= MaxUpgradeLevel)
                {
                    return false;
                }
                return true;
            }
        }

        // CardModel.cs: Pool (without the MockCardPool fallback, which only exists for the game's tests).
        public virtual CardPoolModel Pool
        {
            get
            {
                if (_pool != null)
                {
                    return _pool;
                }
                _pool = ModelDb.AllCardPools.FirstOrDefault((CardPoolModel pool) => pool.AllCardIds.Contains(Id));
                if (_pool != null)
                {
                    return _pool;
                }
                throw new InvalidProgramException($"Card {this} is not in any card pool!");
            }
        }

        public CardModel ToMutable()
        {
            AssertCanonical();
            CardModel c = (CardModel)MemberwiseClone();
            c.IsMutable = true;
            c._canonicalInstance = this;
            return c;
        }
        // Only SpoilsMap overrides AfterCreated (it is not in any reward / merchant pool).
        public void AfterCreated() { }
    }

    public class RelicModel : AbstractModel
    {
        public RelicRarity Rarity;
        public bool IsAllowedInShops;
        public int MerchantCostOverride = -1;
        public RelicAllowedKind AllowedKind;
        private RelicModel _canonicalInstance;
        public RelicModel CanonicalInstance => IsMutable ? _canonicalInstance : this;

        // RelicModel.cs: MerchantCost, verbatim (subclass overrides are literals, see ModelData.g.cs).
        public virtual int MerchantCost => MerchantCostOverride >= 0 ? MerchantCostOverride : Rarity switch
        {
            RelicRarity.Common => 175,
            RelicRarity.Uncommon => 225,
            RelicRarity.Rare => 275,
            RelicRarity.Shop => 200,
            RelicRarity.Ancient => 999999999,
            RelicRarity.Starter => 999999999,
            RelicRarity.Event => 999999999,
            RelicRarity.None => 1,
            _ => throw new InvalidOperationException($"Relic {Id} has invalid merchant rarity {Rarity}."),
        };

        // RelicModel.IsAllowed and its overrides. Each case is the verbatim body of the overrides the
        // generator classified into that kind (tools/gen_oracle_stubs.py: relic_allowed_kind).
        public virtual bool IsAllowed(IRunState runState)
        {
            switch (AllowedKind)
            {
                case RelicAllowedKind.Always:
                    return true;
                case RelicAllowedKind.BeforeAct3TreasureChest: // Girya, Shovel, the eggs, ...
                    return RelicModel.IsBeforeAct3TreasureChest(runState);
                case RelicAllowedKind.SingleplayerOnly: // SilverCrucible, WingedBoots
                    return runState.Players.Count == 1;
                case RelicAllowedKind.MultiplayerOnly: // MassiveScroll
                    return runState.Players.Count > 1;
                case RelicAllowedKind.LastingCandy: // LastingCandy.cs
                    if (runState.Players.Any((Player p) =>
                    {
                        if (p != null && p.Character is Ironclad)
                        {
                            UnlockState unlockState = p.UnlockState;
                            if (unlockState != null)
                            {
                                return unlockState.NumberOfRuns == 0;
                            }
                        }
                        return false;
                    }))
                    {
                        return false;
                    }
                    return RelicModel.IsBeforeAct3TreasureChest(runState);
                default:
                    throw new InvalidOperationException();
            }
        }

        // RelicModel.cs: IsBeforeAct3TreasureChest, verbatim.
        protected static bool IsBeforeAct3TreasureChest(IRunState runState)
        {
            int num = ((runState.Players.Count > 1) ? 38 : 41);
            return runState.TotalFloor < num;
        }

        public RelicModel ToMutable()
        {
            AssertCanonical();
            RelicModel r = (RelicModel)MemberwiseClone();
            r.IsMutable = true;
            r._canonicalInstance = this;
            return r;
        }
    }

    public class PotionModel : AbstractModel
    {
        public PotionRarity Rarity;
        public bool CanBeGeneratedInCombat;
        private PotionModel _canonicalInstance;
        public PotionModel CanonicalInstance => IsMutable ? _canonicalInstance : this;
        public PotionModel ToMutable()
        {
            AssertCanonical();
            PotionModel p = (PotionModel)MemberwiseClone();
            p.IsMutable = true;
            p._canonicalInstance = this;
            return p;
        }
    }

    public class EncounterModel : AbstractModel
    {
        public RoomType RoomType;
        public bool IsWeak;
        public EncounterTag[] TagArray;
        public IEnumerable<EncounterTag> Tags => TagArray;

        // EncounterModel.cs: MinGoldReward / MaxGoldReward, verbatim (only FakeMerchantEventEncounter overrides them).
        public virtual int MinGoldReward
        {
            get
            {
                double num = RoomType switch
                {
                    RoomType.Monster => 10,
                    RoomType.Elite => 35,
                    RoomType.Boss => 100,
                    _ => 0,
                };
                if (AscensionHelper.HasAscension(AscensionLevel.Poverty))
                {
                    num *= AscensionHelper.PovertyAscensionGoldMultiplier;
                }
                return (int)num;
            }
        }

        public virtual int MaxGoldReward
        {
            get
            {
                double num = RoomType switch
                {
                    RoomType.Monster => 20,
                    RoomType.Elite => 45,
                    RoomType.Boss => 100,
                    _ => 0,
                };
                if (AscensionHelper.HasAscension(AscensionLevel.Poverty))
                {
                    num *= AscensionHelper.PovertyAscensionGoldMultiplier;
                }
                return (int)num;
            }
        }

        // EncounterModel.cs: SharesTagsWith, verbatim.
        public bool SharesTagsWith(EncounterModel? other)
        {
            if (other != null)
            {
                return Tags.Intersect(other.Tags).Any();
            }
            return false;
        }
    }

    public class EventModel : AbstractModel
    {
        // Per-event IsAllowed overrides are not modelled (RoomSet.EnsureNextEventIsValid is not exercised).
        public virtual bool IsAllowed(IRunState runState) => throw new NotSupportedException();
    }
    public class AncientEventModel : EventModel { }

    public class CardPoolModel : AbstractModel
    {
        public CardModel[] Cards;
        private HashSet<ModelId> _allCardIds;
        public virtual IEnumerable<CardModel> AllCards => Cards;
        // CardPoolModel.cs: AllCardIds, verbatim.
        public IEnumerable<ModelId> AllCardIds => _allCardIds ?? (_allCardIds = AllCards.Select((CardModel c) => c.Id).ToHashSet());

        // CardPoolModel.cs: GetUnlockedCards, verbatim.
        public IEnumerable<CardModel> GetUnlockedCards(UnlockState unlockState, CardMultiplayerConstraint multiplayerConstraint)
        {
            List<CardModel> list = FilterThroughEpochs(unlockState, AllCards).ToList();
            switch (multiplayerConstraint)
            {
            case CardMultiplayerConstraint.MultiplayerOnly:
                list.RemoveAll((CardModel c) => c.MultiplayerConstraint == CardMultiplayerConstraint.SingleplayerOnly);
                break;
            case CardMultiplayerConstraint.SingleplayerOnly:
                list.RemoveAll((CardModel c) => c.MultiplayerConstraint == CardMultiplayerConstraint.MultiplayerOnly);
                break;
            }
            return list;
        }

        // CardPoolModel.cs: FilterThroughEpochs (base). The per-pool overrides only remove the cards of
        // epochs that are not revealed; with everything unlocked they return `cards.ToList()` too.
        protected virtual IEnumerable<CardModel> FilterThroughEpochs(UnlockState unlockState, IEnumerable<CardModel> cards)
        {
            return cards.ToList();
        }
    }

    public class RelicPoolModel : AbstractModel
    {
        public RelicModel[] Relics;
        public IEnumerable<RelicModel> AllRelics => Relics;
        // <X>RelicPool.GetUnlockedRelics: `AllRelics.ToList()` minus the relics of unrevealed epochs (none here).
        public virtual IEnumerable<RelicModel> GetUnlockedRelics(UnlockState unlockState)
        {
            List<RelicModel> list = AllRelics.ToList();
            return list;
        }
    }

    public class PotionPoolModel : AbstractModel
    {
        public PotionModel[] Potions;
        public IEnumerable<PotionModel> AllPotions => Potions;
        // <X>PotionPool.GetUnlockedPotions: `AllPotions.ToList()` minus the potions of unrevealed epochs (none here).
        public virtual IEnumerable<PotionModel> GetUnlockedPotions(UnlockState unlockState)
        {
            List<PotionModel> list = AllPotions.ToList();
            return list;
        }
    }

    public class CharacterModel : AbstractModel
    {
        public CardPoolModel CardPool;
        public RelicPoolModel RelicPool;
        public PotionPoolModel PotionPool;
    }

    // Stand-in for ActModel and its four subclasses (the original drags in textures, scenes and audio).
    public class ActModel : AbstractModel
    {
        protected RoomSet _rooms;
        private IEnumerable<EncounterModel>? _allEncounters;
        private IEnumerable<EncounterModel>? _allWeakEncounters;
        private IEnumerable<EncounterModel>? _allRegularEncounters;
        private IEnumerable<EncounterModel>? _allEliteEncounters;
        private IEnumerable<EncounterModel>? _allBossEncounters;
        private List<AncientEventModel>? _sharedAncientSubset;

        // Per-act data (Models.Acts/*.cs), see ModelData.g.cs.
        public int Index;
        public bool IsDefault;
        public int NumberOfWeakEncounters;
        public int BaseNumberOfRooms;
        public EncounterModel[] EncounterArray;
        public AncientEventModel[] AncientArray;
        public EventModel[] EventArray;
        public EncounterModel[] BossDiscoveryOrderArray;
        public IEnumerable<EncounterModel> BossDiscoveryOrder => BossDiscoveryOrderArray;
        public IEnumerable<AncientEventModel> AllAncients => AncientArray;
        public IEnumerable<EventModel> AllEvents => EventArray;
        public IEnumerable<EncounterModel> GenerateAllEncounters() => EncounterArray;

        // ---- ActModel.cs, verbatim members ----
        public IEnumerable<EncounterModel> AllEncounters => _allEncounters ?? (_allEncounters = GenerateAllEncounters());

        public IEnumerable<EncounterModel> AllWeakEncounters => _allWeakEncounters ?? (_allWeakEncounters = AllEncounters.Where((EncounterModel e) => e != null && e.RoomType == RoomType.Monster && e.IsWeak));

        public IEnumerable<EncounterModel> AllRegularEncounters => _allRegularEncounters ?? (_allRegularEncounters = AllEncounters.Where((EncounterModel e) => e != null && e.RoomType == RoomType.Monster && !e.IsWeak));

        public IEnumerable<EncounterModel> AllEliteEncounters => _allEliteEncounters ?? (_allEliteEncounters = AllEncounters.Where((EncounterModel e) => e.RoomType == RoomType.Elite));

        public IEnumerable<EncounterModel> AllBossEncounters => _allBossEncounters ?? (_allBossEncounters = AllEncounters.Where((EncounterModel e) => e.RoomType == RoomType.Boss));

        public EncounterModel BossEncounter => _rooms.Boss;

        public EncounterModel? SecondBossEncounter => _rooms.SecondBoss;

        public bool HasSecondBoss => _rooms.HasSecondBoss;

        public AncientEventModel Ancient => _rooms.Ancient;

        public int GetNumberOfRooms(bool isMultiplayer)
        {
            int num = BaseNumberOfRooms;
            if (isMultiplayer)
            {
                num--;
            }
            return num;
        }

        public void SetSharedAncientSubset(List<AncientEventModel> sharedAncientSubset)
        {
            AssertMutable();
            _sharedAncientSubset = new List<AncientEventModel>();
            _sharedAncientSubset.AddRange(sharedAncientSubset);
        }

        public void GenerateRooms(Rng rng, UnlockState unlockState, bool isMultiplayer = false)
        {
            AssertMutable();
            List<EventModel> list = AllEvents.Concat(ModelDb.AllSharedEvents).ToList();
            if (!unlockState.IsEpochRevealed<Event1Epoch>())
            {
                list.RemoveAll((EventModel e) => Event1Epoch.Events.Any((EventModel ev) => ev.Id == e.Id));
            }
            if (!unlockState.IsEpochRevealed<Event2Epoch>())
            {
                list.RemoveAll((EventModel e) => Event2Epoch.Events.Any((EventModel ev) => ev.Id == e.Id));
            }
            if (!unlockState.IsEpochRevealed<Event3Epoch>())
            {
                list.RemoveAll((EventModel e) => Event3Epoch.Events.Any((EventModel ev) => ev.Id == e.Id));
            }
            _rooms.events.AddRange(list.UnstableShuffle(rng));
            GrabBag<EncounterModel> grabBag = new GrabBag<EncounterModel>();
            for (int num = 0; num < NumberOfWeakEncounters; num++)
            {
                if (!grabBag.Any())
                {
                    foreach (EncounterModel allWeakEncounter in AllWeakEncounters)
                    {
                        grabBag.Add(allWeakEncounter, 1.0);
                    }
                }
                AddWithoutRepeatingTags(_rooms.normalEncounters, grabBag, rng);
            }
            GrabBag<EncounterModel> grabBag2 = new GrabBag<EncounterModel>();
            for (int num2 = NumberOfWeakEncounters; num2 < GetNumberOfRooms(isMultiplayer); num2++)
            {
                if (!grabBag2.Any())
                {
                    foreach (EncounterModel allRegularEncounter in AllRegularEncounters)
                    {
                        grabBag2.Add(allRegularEncounter, 1.0);
                    }
                }
                AddWithoutRepeatingTags(_rooms.normalEncounters, grabBag2, rng);
            }
            GrabBag<EncounterModel> grabBag3 = new GrabBag<EncounterModel>();
            for (int num3 = 0; num3 < 15; num3++)
            {
                if (!grabBag3.Any())
                {
                    foreach (EncounterModel allEliteEncounter in AllEliteEncounters)
                    {
                        grabBag3.Add(allEliteEncounter, 1.0);
                    }
                }
                AddWithoutRepeatingTags(_rooms.eliteEncounters, grabBag3, rng);
            }
            _rooms.Boss = rng.NextItem(AllBossEncounters);
            _rooms.Ancient = rng.NextItem(GetUnlockedAncients(unlockState).Concat(_sharedAncientSubset ?? new List<AncientEventModel>()));
        }

        public void ApplyDiscoveryOrderModifications(UnlockState unlockState)
        {
            foreach (EncounterModel item in BossDiscoveryOrder)
            {
                if (!unlockState.HasSeenEncounter(item))
                {
                    _rooms.Boss = item;
                    break;
                }
            }
            ApplyActDiscoveryOrderModifications(unlockState);
        }

        private static void AddWithoutRepeatingTags(ICollection<EncounterModel> encounters, GrabBag<EncounterModel> grabBag, Rng rng)
        {
            EncounterModel encounterModel = grabBag.GrabAndRemove(rng, (EncounterModel e) => !e.SharesTagsWith(encounters.LastOrDefault()) && e != encounters.LastOrDefault());
            if (encounterModel == null)
            {
                encounterModel = grabBag.GrabAndRemove(rng);
            }
            if (encounterModel != null)
            {
                encounters.Add(encounterModel);
            }
        }

        public void SetSecondBossEncounter(EncounterModel? encounter)
        {
            AssertMutable();
            if (encounter != null && encounter.RoomType != RoomType.Boss)
            {
                throw new ArgumentException("The encounter must be a boss.");
            }
            _rooms.SecondBoss = encounter;
        }

        public static IEnumerable<ActModel> GetRandomList(Rng rng, UnlockState unlockState, bool isMultiplayer)
        {
            IReadOnlyList<IReadOnlyList<ActModel>> actsByIndex = ModelDb.ActsByIndex;
            List<ActModel> list = new List<ActModel>();
            for (int i = 0; i < actsByIndex.Count; i++)
            {
                ActModel actModel = null;
                List<ActModel> list2 = new List<ActModel>();
                foreach (ActModel item in actsByIndex[i])
                {
                    if (item.IsUnlocked(unlockState))
                    {
                        if (!item.IsDefault && !isMultiplayer && !SaveManager.Instance.Progress.DiscoveredActs.Contains(item.Id) && TestMode.IsOff)
                        {
                            actModel = item;
                            break;
                        }
                        list2.Add(item);
                    }
                }
                if (actModel == null)
                {
                    actModel = rng.NextItem(list2) ?? throw new InvalidOperationException($"No unlocked acts for index {i}!");
                }
                list.Add(actModel);
            }
            return list;
        }
        // ---- end of verbatim ActModel.cs members ----

        public RoomSet Rooms => _rooms;
        public List<AncientEventModel> SharedAncientSubset => _sharedAncientSubset;

        public ActModel ToMutable()
        {
            AssertCanonical();
            ActModel a = (ActModel)MemberwiseClone();
            a.IsMutable = true;
            a._rooms = new RoomSet(); // ActModel.DeepCloneFields
            return a;
        }

        // Models.Acts/<Act>.cs: IsUnlocked (Underdocks: `unlockState.IsEpochRevealed<UnderdocksEpoch>()`, the others: true).
        public bool IsUnlocked(UnlockState unlockState)
        {
            if (ClassName == "Underdocks") return unlockState.IsEpochRevealed<UnderdocksEpoch>();
            return true;
        }

        // Models.Acts/<Act>.cs: GetUnlockedAncients, verbatim per act.
        public IEnumerable<AncientEventModel> GetUnlockedAncients(UnlockState unlockState)
        {
            switch (ClassName)
            {
                case "Overgrowth":
                case "Underdocks":
                {
                    List<AncientEventModel> list = AllAncients.ToList();
                    if (!unlockState.IsEpochRevealed<NeowEpoch>())
                    {
                        list.Remove(ModelDb.AncientEvent<Neow>());
                    }
                    return list;
                }
                case "Hive":
                {
                    List<AncientEventModel> list = AllAncients.ToList();
                    if (!unlockState.IsEpochRevealed<OrobasEpoch>())
                    {
                        list.Remove(ModelDb.AncientEvent<Orobas>());
                    }
                    return list;
                }
                case "Glory":
                    return AllAncients.ToList();
                default:
                    throw new InvalidOperationException(ClassName);
            }
        }

        // Models.Acts/<Act>.cs: ApplyActDiscoveryOrderModifications. Empty for Underdocks, Hive and Glory;
        // Overgrowth only acts when `unlockState.NumberOfRuns == 0` (the scripted first run), never here.
        protected void ApplyActDiscoveryOrderModifications(UnlockState unlockState)
        {
            if (ClassName == "Overgrowth" && unlockState.NumberOfRuns == 0)
            {
                throw new NotSupportedException("first-run room order is not modelled by the oracle");
            }
        }

        // Models.Acts/<Act>.cs: GetMapPointTypes, verbatim per act.
        public MapPointTypeCounts GetMapPointTypes(Rng mapRng)
        {
            switch (ClassName)
            {
                case "Hive": { int restCount = mapRng.NextGaussianInt(6, 1, 6, 7); int unknownCount = MapPointTypeCounts.StandardRandomUnknownCount(mapRng) - 1; return new MapPointTypeCounts(unknownCount, restCount); }
                case "Glory": { int restCount = mapRng.NextInt(5, 7); int unknownCount = MapPointTypeCounts.StandardRandomUnknownCount(mapRng) - 1; return new MapPointTypeCounts(unknownCount, restCount); }
                default: { int restCount = mapRng.NextGaussianInt(7, 1, 6, 7); int unknownCount = MapPointTypeCounts.StandardRandomUnknownCount(mapRng); return new MapPointTypeCounts(unknownCount, restCount); }
            }
        }
    }

    public static class ModelDb
    {
        static readonly Dictionary<string, AbstractModel> _byClass = new();
        static readonly Dictionary<ModelId, AbstractModel> _byId = new();
        static List<ActModel> _acts;
        static List<List<ActModel>> _actsByIndex;
        static List<CharacterModel> _characters;
        static List<EventModel> _sharedEvents;
        static List<AncientEventModel> _sharedAncients;
        static List<CardPoolModel> _sharedCardPools;
        static readonly List<EncounterModel> _encounters = new();
        static bool _loaded;

        public static void EnsureLoaded()
        {
            if (_loaded) return;
            _loaded = true;
            OracleModelData.Load();
        }

        static T Reg<T>(T m, string category, string cls, string entry) where T : AbstractModel
        {
            m.Id = new ModelId(category, entry);
            m.ClassName = cls;
            _byClass.Add(category + "/" + cls, m);
            _byId.Add(m.Id, m);
            return m;
        }
        static T Get<T>(string category, string cls) where T : AbstractModel => (T)_byClass[category + "/" + cls];

        public static void AddCard(string cls, string entry, CardType type, CardRarity rarity, CardMultiplayerConstraint mp, int maxUpgrade, bool genInCombat)
        {
            CardModel c = cls == "AscendersBane" ? new MegaCrit.Sts2.Core.Models.Cards.AscendersBane() : new CardModel();
            c.Type = type; c.Rarity = rarity; c.MultiplayerConstraint = mp; c.MaxUpgradeLevel = maxUpgrade; c.CanBeGeneratedInCombat = genInCombat;
            Reg(c, "CARD", cls, entry);
        }
        public static void AddRelic(string cls, string entry, RelicRarity rarity, bool allowedInShops, int merchantCost, RelicAllowedKind allowed)
        {
            RelicModel r = cls == "Circlet" ? new MegaCrit.Sts2.Core.Models.Relics.Circlet() : new RelicModel();
            r.Rarity = rarity; r.IsAllowedInShops = allowedInShops; r.MerchantCostOverride = merchantCost; r.AllowedKind = allowed;
            Reg(r, "RELIC", cls, entry);
        }
        public static void AddPotion(string cls, string entry, PotionRarity rarity, bool genInCombat)
        {
            Reg(new PotionModel { Rarity = rarity, CanBeGeneratedInCombat = genInCombat }, "POTION", cls, entry);
        }
        public static void AddEncounter(string cls, string entry, RoomType room, bool weak, EncounterTag[] tags)
        {
            _encounters.Add(Reg(new EncounterModel { RoomType = room, IsWeak = weak, TagArray = tags }, "ENCOUNTER", cls, entry));
        }
        public static void AddEvent(string cls, string entry, bool ancient)
        {
            EventModel e = cls switch
            {
                "Darv" => new Darv(), "Neow" => new Neow(), "Orobas" => new Orobas(),
                _ => ancient ? new AncientEventModel() : new EventModel(),
            };
            Reg(e, "EVENT", cls, entry);
        }
        public static void AddCardPool(string cls, string entry, string[] members)
        {
            CardPoolModel p = cls == "ColorlessCardPool" ? new ColorlessCardPool() : new CardPoolModel();
            p.Cards = members.Select(m => Get<CardModel>("CARD", m)).ToArray();
            Reg(p, "CARD_POOL", cls, entry);
        }
        public static void AddRelicPool(string cls, string entry, string[] members)
        {
            RelicPoolModel p = cls == "SharedRelicPool" ? new SharedRelicPool() : new RelicPoolModel();
            p.Relics = members.Select(m => Get<RelicModel>("RELIC", m)).ToArray();
            Reg(p, "RELIC_POOL", cls, entry);
        }
        public static void AddPotionPool(string cls, string entry, string[] members)
        {
            PotionPoolModel p = cls == "SharedPotionPool" ? new SharedPotionPool() : new PotionPoolModel();
            p.Potions = members.Select(m => Get<PotionModel>("POTION", m)).ToArray();
            Reg(p, "POTION_POOL", cls, entry);
        }
        public static void AddCharacter(string cls, string entry, string cardPool, string relicPool, string potionPool)
        {
            CharacterModel c = cls switch { "Deprived" => new Deprived(), "Ironclad" => new Ironclad(), _ => new CharacterModel() };
            c.CardPool = cardPool == null ? null : Get<CardPoolModel>("CARD_POOL", cardPool);
            c.RelicPool = relicPool == null ? null : Get<RelicPoolModel>("RELIC_POOL", relicPool);
            c.PotionPool = potionPool == null ? null : Get<PotionPoolModel>("POTION_POOL", potionPool);
            Reg(c, "CHARACTER", cls, entry);
        }
        public static void AddAct(string cls, string entry, int index, bool isDefault, int weak, int rooms, string[] events, string[] encounters, string[] ancients, string[] bossDiscoveryOrder)
        {
            Reg(new ActModel
            {
                Index = index, IsDefault = isDefault, NumberOfWeakEncounters = weak, BaseNumberOfRooms = rooms,
                EventArray = events.Select(e => Get<EventModel>("EVENT", e)).ToArray(),
                EncounterArray = encounters.Select(e => Get<EncounterModel>("ENCOUNTER", e)).ToArray(),
                AncientArray = ancients.Select(e => (AncientEventModel)Get<EventModel>("EVENT", e)).ToArray(),
                BossDiscoveryOrderArray = bossDiscoveryOrder.Select(e => Get<EncounterModel>("ENCOUNTER", e)).ToArray(),
            }, "ACT", cls, entry);
        }
        public static void SetOrders(string[] acts, string[] characters, string[] sharedEvents, string[] sharedAncients, string[] sharedCardPools)
        {
            _acts = acts.Select(a => Get<ActModel>("ACT", a)).ToList();
            _characters = characters.Select(c => Get<CharacterModel>("CHARACTER", c)).ToList();
            _sharedEvents = sharedEvents.Select(e => Get<EventModel>("EVENT", e)).ToList();
            _sharedAncients = sharedAncients.Select(e => (AncientEventModel)Get<EventModel>("EVENT", e)).ToList();
            _sharedCardPools = sharedCardPools.Select(p => Get<CardPoolModel>("CARD_POOL", p)).ToList();
        }

        public static T Card<T>() where T : CardModel => (T)Get<CardModel>("CARD", typeof(T).Name);
        public static T Relic<T>() where T : RelicModel => (T)Get<RelicModel>("RELIC", typeof(T).Name);
        public static T CardPool<T>() where T : CardPoolModel => (T)Get<CardPoolModel>("CARD_POOL", typeof(T).Name);
        public static T RelicPool<T>() where T : RelicPoolModel => (T)Get<RelicPoolModel>("RELIC_POOL", typeof(T).Name);
        public static T PotionPool<T>() where T : PotionPoolModel => (T)Get<PotionPoolModel>("POTION_POOL", typeof(T).Name);
        public static T Character<T>() where T : CharacterModel => (T)Get<CharacterModel>("CHARACTER", typeof(T).Name);
        public static T AncientEvent<T>() where T : AncientEventModel => (T)Get<EventModel>("EVENT", typeof(T).Name);
        public static T GetById<T>(ModelId id) where T : AbstractModel => (T)_byId[id];
        public static T GetByIdOrNull<T>(ModelId id) where T : AbstractModel => _byId.TryGetValue(id, out AbstractModel m) ? m as T : null;
        public static ModelId GetId<T>() where T : AbstractModel => _byClass.Values.First(m => m.GetType() == typeof(T)).Id;

        public static CharacterModel CharacterByName(string cls) => Get<CharacterModel>("CHARACTER", cls);
        public static ActModel ActByName(string cls) => Get<ActModel>("ACT", cls);

        public static IEnumerable<ActModel> Acts { get { EnsureLoaded(); return _acts; } }
        public static IEnumerable<CharacterModel> AllCharacters => _characters;
        public static IEnumerable<EventModel> AllSharedEvents => _sharedEvents;
        public static IEnumerable<AncientEventModel> AllSharedAncients => _sharedAncients;
        public static IEnumerable<EncounterModel> AllEncounters => _encounters;
        public static IEnumerable<T> AllOf<T>() where T : AbstractModel => _byClass.Values.OfType<T>();
        public static IEnumerable<CardPoolModel> AllSharedCardPools => _sharedCardPools;

        // ModelDb.cs: AllCharacterCardPools / AllCardPools, verbatim.
        public static IEnumerable<CardPoolModel> AllCharacterCardPools => AllCharacters.Select((CharacterModel c) => c.CardPool);
        public static IEnumerable<CardPoolModel> AllCardPools => AllCharacterCardPools.Concat(AllSharedCardPools).Distinct();

        // ModelDb.cs: ActsByIndex, verbatim.
        public static IReadOnlyList<IReadOnlyList<ActModel>> ActsByIndex
        {
            get
            {
                if (_actsByIndex != null)
                {
                    return _actsByIndex;
                }
                _actsByIndex = new List<List<ActModel>>();
                foreach (ActModel act in Acts)
                {
                    if (act.Index >= 0)
                    {
                        for (int i = _actsByIndex.Count; i <= act.Index; i++)
                        {
                            _actsByIndex.Add(new List<ActModel>());
                        }
                        _actsByIndex[act.Index].Add(act);
                    }
                }
                return _actsByIndex;
            }
        }
    }
}

namespace MegaCrit.Sts2.Core.Entities.Players
{
    public class ExtraPlayerFields { public int CardShopRemovalsUsed; }
    // CombatState.CreateCard(canonical, owner): a mutable copy owned by the player (combat bookkeeping left out).
    public class CombatStateStub { public CardModel CreateCard(CardModel c, Player p) { CardModel m = c.ToMutable(); m.Owner = p; return m; } }
    public class CreatureStub { public CombatStateStub CombatState { get; } = new CombatStateStub(); }
    public class DeckStub
    {
        public List<CardModel> Cards = new();
        public void AddInternal(CardModel card, int index, bool silent) { Cards.Add(card); }
    }

    public class Player
    {
        private IRunState _runState;
        public CharacterModel Character { get; }
        public ulong NetId { get; }
        public UnlockState UnlockState { get; }
        public RelicGrabBag RelicGrabBag { get; }
        public PlayerRngSet PlayerRng { get; private set; }
        public PlayerOddsSet PlayerOdds { get; private set; }
        public ExtraPlayerFields ExtraFields { get; } = new ExtraPlayerFields();
        public DeckStub Deck { get; } = new DeckStub();
        public CreatureStub Creature { get; } = new CreatureStub();
        public int Gold = 99;
        public int MaxPotionCount = 3;
        public IRunState RunState { get => _runState; set => _runState = value; }

        // Player.CreateForNewRun: `new Player(character, netId, ..., new RelicGrabBag(), unlockState)` (starting inventory is not modelled).
        public Player(CharacterModel character, UnlockState unlockState, ulong netId)
        {
            Character = character;
            UnlockState = unlockState;
            NetId = netId;
            RelicGrabBag = new RelicGrabBag();
        }

        // Player.cs: InitializeSeed, verbatim.
        public void InitializeSeed(string seed)
        {
            PlayerRng = new PlayerRngSet((uint)(StringHelper.GetDeterministicHashCode(seed) + _runState.GetPlayerSlotIndex(this)));
            PlayerOdds = new PlayerOddsSet(PlayerRng);
        }

        // Player.cs: PopulateRelicGrabBagIfNecessary, verbatim.
        public void PopulateRelicGrabBagIfNecessary(Rng rng)
        {
            if (!RelicGrabBag.IsPopulated)
            {
                RelicGrabBag.Populate(this, rng);
            }
        }

        public void SubtractFromMaxPotionCount(int n) { MaxPotionCount -= n; }
    }
}

namespace MegaCrit.Sts2.Core.Runs
{
    public class ExtraRunFields { public bool StartedWithNeow; }

    // What the compiled sources read from a run.
    public interface IRunState
    {
        IReadOnlyList<Player> Players { get; }
        IReadOnlyList<ActModel> Acts { get; }
        ActModel Act { get; }
        int CurrentActIndex { get; }
        RunRngSet Rng { get; }
        RunOddsSet Odds { get; }
        UnlockState UnlockState { get; }
        RelicGrabBag SharedRelicGrabBag { get; }
        IReadOnlyList<IReadOnlyList<MapPointHistoryEntry>> MapPointHistory { get; }
        MapPointHistoryEntry CurrentMapPointHistoryEntry { get; }
        AbstractRoom CurrentRoom { get; }
        int TotalFloor { get; }
        int GetPlayerSlotIndex(Player player);
        CardModel CreateCard(CardModel canonicalCard, Player owner);
        T CreateCard<T>(Player owner) where T : CardModel;

        // IRunState.cs: CardMultiplayerConstraint, verbatim.
        CardMultiplayerConstraint CardMultiplayerConstraint
        {
            get
            {
                if (Players.Count <= 1)
                {
                    return CardMultiplayerConstraint.SingleplayerOnly;
                }
                return CardMultiplayerConstraint.MultiplayerOnly;
            }
        }
    }

    public class RunState : IRunState
    {
        private readonly List<Player> _players = new List<Player>();
        public readonly List<List<MapPointHistoryEntry>> History = new();
        public IReadOnlyList<Player> Players => _players;
        public IReadOnlyList<ActModel> Acts { get; }
        public int CurrentActIndex { get; set; }
        public ActModel Act => Acts[CurrentActIndex];
        public RunRngSet Rng { get; }
        public RunOddsSet Odds { get; }
        public RelicGrabBag SharedRelicGrabBag { get; }
        public UnlockState UnlockState { get; }
        public int AscensionLevel { get; }
        public GameMode GameMode { get; }
        public ExtraRunFields ExtraFields { get; } = new ExtraRunFields();
        public HashSet<ModelId> VisitedEventIds { get; } = new();
        public AbstractRoom CurrentRoom { get; set; }
        public MapPointHistoryEntry CurrentMapPointHistoryEntry => null;
        public IReadOnlyList<IReadOnlyList<MapPointHistoryEntry>> MapPointHistory => History;

        // RunState.cs: TotalFloor, verbatim.
        public int TotalFloor => MapPointHistory.Sum((IReadOnlyList<MapPointHistoryEntry> c) => c.Count);

        // RunState.cs: CreateForNewRun + CreateShared + the private constructor (multiplayer scaling, badges and
        // deck registration left out; UnlockState is the single player's).
        public static RunState CreateForNewRun(IReadOnlyList<Player> players, IReadOnlyList<ActModel> acts, GameMode gameMode, int ascensionLevel, string seed)
        {
            RunRngSet runRngSet = new RunRngSet(seed);
            RunOddsSet odds = new RunOddsSet(runRngSet.UnknownMapPoint);
            RunState result = new RunState(players, acts, gameMode, 0, runRngSet, odds, new RelicGrabBag(refreshAllowed: true), ascensionLevel);
            foreach (Player player in players)
            {
                player.RunState = result;
            }
            foreach (Player player in players)
            {
                player.InitializeSeed(seed);
            }
            return result;
        }

        private RunState(IReadOnlyList<Player> players, IReadOnlyList<ActModel> acts, GameMode gameMode, int currentActIndex, RunRngSet rng, RunOddsSet odds, RelicGrabBag sharedRelicGrabBag, int ascensionLevel)
        {
            foreach (ActModel act in acts)
            {
                act.AssertMutable();
            }
            _players.AddRange(players);
            Acts = acts;
            GameMode = gameMode;
            CurrentActIndex = currentActIndex;
            Rng = rng;
            Odds = odds;
            SharedRelicGrabBag = sharedRelicGrabBag;
            UnlockState = players.Count > 0 && players[0] != null ? players[0].UnlockState : UnlockState.all;
            AscensionLevel = ascensionLevel;
        }

        // For the map goldens: a run that only carries a seed, an act and a player count.
        public static RunState ForMap(string seed, ActModel act)
        {
            return new RunState(new Player[] { null }, new[] { act }, GameMode.Standard, 0, new RunRngSet(seed), null, null, 0);
        }

        // RunState.cs: GetPlayerSlotIndex, verbatim.
        public int GetPlayerSlotIndex(Player player)
        {
            return Players.IndexOf(player);
        }

        // RunState.cs: CreateCard, verbatim (AddCard only registers the card and sets its owner).
        public T CreateCard<T>(Player owner) where T : CardModel
        {
            return (T)CreateCard(ModelDb.Card<T>(), owner);
        }

        public CardModel CreateCard(CardModel canonicalCard, Player owner)
        {
            CardModel cardModel = canonicalCard.ToMutable();
            AddCard(cardModel, owner);
            cardModel.AfterCreated();
            return cardModel;
        }

        public void AddCard(CardModel card, Player owner)
        {
            if (!card.HasBeenRemovedFromState)
            {
                card.Owner = owner;
            }
        }
    }

    public class RewardSynchronizerStub
    {
        public void SyncLocalGoldLost(int g) { }
        public void SyncLocalObtainedCard(CardModel c) { }
        public void SyncLocalObtainedRelic(RelicModel r) { }
        public void SyncLocalObtainedPotion(PotionModel p) { }
    }
    public class OneOffSynchronizerStub { public Task<bool> DoLocalMerchantCardRemoval(int gold, bool cancelable) => Task.FromResult(true); }

    public class RunManager
    {
        public static RunManager Instance { get; } = new RunManager();
        public RunState State;
        public AscensionManager AscensionManager = new AscensionManager(0);
        public bool ForceDiscoveryOrderModifications;
        public bool ForceInProgress;
        public RewardSynchronizerStub RewardSynchronizer = new();
        public OneOffSynchronizerStub OneOffSynchronizer = new();

        public bool IsInProgress => State != null || ForceInProgress;

        // RunManager.cs: HasAscension, verbatim.
        public bool HasAscension(AscensionLevel level)
        {
            if (!IsInProgress)
            {
                return false;
            }
            return AscensionManager.HasLevel(level);
        }

        // RunManager.cs: SetUpNewSingleplayer (State, `AscensionManager = new AscensionManager(State.AscensionLevel)` from
        // InitializeShared, InitializeNewRun, GenerateRooms; networking / synchronizers left out).
        public void SetUpNewSingleplayer(RunState state)
        {
            State = state;
            AscensionManager = new AscensionManager(State.AscensionLevel);
            ForceInProgress = false;
            InitializeNewRun();
            GenerateRooms();
        }

        public void CleanUp() { State = null; ForceInProgress = false; AscensionManager = new AscensionManager(0); }

        // RunManager.cs: InitializeNewRun, verbatim (no modifiers; ApplyAscensionEffects is `AscensionManager.ApplyEffectsTo(player)`).
        private void InitializeNewRun()
        {
            State.SharedRelicGrabBag.Populate(ModelDb.RelicPool<SharedRelicPool>().GetUnlockedRelics(State.UnlockState), State.Rng.UpFront);
            foreach (Player player in State.Players)
            {
                player.PopulateRelicGrabBagIfNecessary(State.Rng.UpFront);
            }
            SetStartedWithNeowFlag();
            foreach (Player player2 in State.Players)
            {
                AscensionManager.ApplyEffectsTo(player2);
            }
        }

        // RunManager.cs: SetStartedWithNeowFlag, verbatim.
        private void SetStartedWithNeowFlag()
        {
            State.ExtraFields.StartedWithNeow = State.UnlockState.IsEpochRevealed<NeowEpoch>();
        }

        // RunManager.cs: GenerateRooms, verbatim.
        public void GenerateRooms()
        {
            List<AncientEventModel> list = State.UnlockState.SharedAncients.ToList().UnstableShuffle(State.Rng.UpFront);
            foreach (ActModel item in State.Acts.Skip(1))
            {
                int count = State.Rng.UpFront.NextInt(list.Count + 1);
                List<AncientEventModel> list2 = list.Take(count).ToList();
                list = list.Except(list2).ToList();
                item.SetSharedAncientSubset(list2);
            }
            for (int i = 0; i < State.Acts.Count; i++)
            {
                ActModel act = State.Acts[i];
                act.GenerateRooms(State.Rng.UpFront, State.UnlockState, State.Players.Count > 1);
                if (ShouldApplyTutorialModifications())
                {
                    act.ApplyDiscoveryOrderModifications(State.UnlockState);
                }
                if (i == State.Acts.Count - 1 && AscensionManager.HasLevel(AscensionLevel.DoubleBoss))
                {
                    EncounterModel secondBossEncounter = State.Rng.UpFront.NextItem(act.AllBossEncounters.Where((EncounterModel e) => e.Id != act.BossEncounter.Id));
                    act.SetSecondBossEncounter(secondBossEncounter);
                }
            }
        }

        // RunManager.cs: ShouldApplyTutorialModifications, verbatim.
        public bool ShouldApplyTutorialModifications()
        {
            if (ForceDiscoveryOrderModifications)
            {
                return true;
            }
            if (TestMode.IsOn)
            {
                return false;
            }
            if (State == null)
            {
                return false;
            }
            if (State.GameMode != GameMode.Standard)
            {
                return false;
            }
            return true;
        }
    }
}
