// Thin stubs so verbatim decompiled files compile without Godot or the rest of the game.
using System;
using System.Text.RegularExpressions;

namespace Godot
{
    public static class Mathf
    {
        public static int Max(int a, int b) => Math.Max(a, b);
        public static int Min(int a, int b) => Math.Min(a, b);
    }
}
namespace MegaCrit.Sts2.Core.Multiplayer.Serialization
{
    public class PacketWriter { public void WriteByte(byte b) { } }
    public class PacketReader { public byte ReadByte() => 0; }
    public interface IPacketSerializable { void Serialize(PacketWriter writer); void Deserialize(PacketReader reader); }
}
namespace MegaCrit.Sts2.Core.Entities.Ascension
{
    public enum AscensionLevel { None, SwarmingElites, WearyTraveler, Poverty, TightBelt, AscendersBane, Inflation, Scarcity, ToughEnemies, DeadlyEnemies, DoubleBoss }
}
namespace MegaCrit.Sts2.Core.Helpers
{
    public static class AscensionHelper
    {
        public static int Level;
        public static bool HasAscension(MegaCrit.Sts2.Core.Entities.Ascension.AscensionLevel level) => Level >= (int)level;
    }
}
namespace MegaCrit.Sts2.Core.Models
{
    public class ModelId { public string Category; public string Entry; }
    public class AbstractModel { }
    // Stand-in for the four acts: room count and GetMapPointTypes copied from Models.Acts/*.cs.
    public class ActModel
    {
        public string Name; public int BaseRooms; public bool SecondBoss;
        public bool HasSecondBoss => SecondBoss;
        public int GetNumberOfRooms(bool isMultiplayer) { int num = BaseRooms; if (isMultiplayer) { num--; } return num; }
        public MegaCrit.Sts2.Core.Map.MapPointTypeCounts GetMapPointTypes(MegaCrit.Sts2.Core.Random.Rng mapRng)
        {
            switch (Name)
            {
                case "Hive": { int restCount = mapRng.NextGaussianInt(6, 1, 6, 7); int unknownCount = MegaCrit.Sts2.Core.Map.MapPointTypeCounts.StandardRandomUnknownCount(mapRng) - 1; return new MegaCrit.Sts2.Core.Map.MapPointTypeCounts(unknownCount, restCount); }
                case "Glory": { int restCount = mapRng.NextInt(5, 7); int unknownCount = MegaCrit.Sts2.Core.Map.MapPointTypeCounts.StandardRandomUnknownCount(mapRng) - 1; return new MegaCrit.Sts2.Core.Map.MapPointTypeCounts(unknownCount, restCount); }
                default: { int restCount = mapRng.NextGaussianInt(7, 1, 6, 7); int unknownCount = MegaCrit.Sts2.Core.Map.MapPointTypeCounts.StandardRandomUnknownCount(mapRng); return new MegaCrit.Sts2.Core.Map.MapPointTypeCounts(unknownCount, restCount); }
            }
        }
    }
}
namespace MegaCrit.Sts2.Core.Runs
{
    public class StubRngSet { public uint Seed; }
    // What SpoilsActMap reads from the run.
    public interface IRunState
    {
        MegaCrit.Sts2.Core.Models.ActModel Act { get; }
        System.Collections.Generic.List<MegaCrit.Sts2.Core.Entities.Players.Player> Players { get; }
        StubRngSet Rng { get; }
    }
    public class SpoilsRunState : IRunState
    {
        public MegaCrit.Sts2.Core.Models.ActModel Act { get; set; }
        public System.Collections.Generic.List<MegaCrit.Sts2.Core.Entities.Players.Player> Players { get; } = new System.Collections.Generic.List<MegaCrit.Sts2.Core.Entities.Players.Player> { null };
        public StubRngSet Rng { get; } = new StubRngSet();
    }
    public class RunState
    {
        public StubRngSet Rng = new StubRngSet();
        public int CurrentActIndex;
        public MegaCrit.Sts2.Core.Models.ActModel Act;
        public System.Collections.Generic.List<MegaCrit.Sts2.Core.Entities.Players.Player> Players = new System.Collections.Generic.List<MegaCrit.Sts2.Core.Entities.Players.Player>();
        public int GetPlayerSlotIndex(MegaCrit.Sts2.Core.Entities.Players.Player p) => 0;
    }
}
namespace MegaCrit.Sts2.Core.Entities.Players
{
    public class Player { public MegaCrit.Sts2.Core.Runs.RunState RunState = new MegaCrit.Sts2.Core.Runs.RunState(); }
}
namespace MegaCrit.Sts2.Core.Helpers
{
    // GetDeterministicHashCode / SnakeCase / Slugify copied verbatim from StringHelper.cs
    // (the original file depends on source-generated regex classes and localization).
    public static class StringHelper
    {
        private static readonly Regex Camel = new Regex("([A-Za-z0-9]|\\G(?!^))([A-Z])");
        private static readonly Regex Ws = new Regex("\\s+");
        private static readonly Regex Special = new Regex("[^A-Z0-9_]");
        public static string SnakeCase(string txt) => Camel.Replace(txt.Trim(), "$1_$2").ToLowerInvariant();
        public static string Slugify(string txt)
        {
            string text = Camel.Replace(txt.Trim(), "$1_$2");
            string input = Ws.Replace(text.ToUpperInvariant(), "_");
            return Special.Replace(input, "");
        }
        public static int GetDeterministicHashCode(string str)
        {
            int num = 352654597;
            int num2 = num;
            for (int i = 0; i < str.Length; i += 2)
            {
                num = ((num << 5) + num) ^ str[i];
                if (i == str.Length - 1) break;
                num2 = ((num2 << 5) + num2) ^ str[i + 1];
            }
            return num + num2 * 1566083941;
        }
    }
}
