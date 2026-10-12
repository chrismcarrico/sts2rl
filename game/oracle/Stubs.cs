// Thin stubs so verbatim decompiled files compile without Godot or the rest of the game.
using System;
using System.Text.RegularExpressions;

namespace Godot
{
    public static class Mathf
    {
        public static int Max(int a, int b) => Math.Max(a, b);
        public static int Min(int a, int b) => Math.Min(a, b);
        // Godot's Mathf.RoundToInt / Mathf.Round (GodotSharp Mathf.cs): MathF.Round, i.e. banker's rounding.
        public static int RoundToInt(float s) => (int)MathF.Round(s);
        public static float Round(float s) => MathF.Round(s);
    }
}
namespace MegaCrit.Sts2.Core.Multiplayer.Serialization
{
    public class PacketWriter { public void WriteByte(byte b) { } }
    public class PacketReader { public byte ReadByte() => 0; }
    public interface IPacketSerializable { void Serialize(PacketWriter writer); void Deserialize(PacketReader reader); }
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
