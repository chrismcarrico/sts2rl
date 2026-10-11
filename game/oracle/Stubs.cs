// Thin stubs so verbatim decompiled files compile without Godot or the rest of the game.
using System;
using System.Text.RegularExpressions;

namespace MegaCrit.Sts2.Core.Models
{
    public class ModelId { public string Category; public string Entry; }
}
namespace MegaCrit.Sts2.Core.Runs
{
    public class StubRngSet { public uint Seed; }
    public class StubRunState
    {
        public StubRngSet Rng = new StubRngSet();
        public int GetPlayerSlotIndex(MegaCrit.Sts2.Core.Entities.Players.Player p) => 0;
    }
}
namespace MegaCrit.Sts2.Core.Entities.Players
{
    public class Player { public MegaCrit.Sts2.Core.Runs.StubRunState RunState = new MegaCrit.Sts2.Core.Runs.StubRunState(); }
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
