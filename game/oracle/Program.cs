using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.Json;
using MegaCrit.Sts2.Core.Extensions;
using MegaCrit.Sts2.Core.Helpers;
using MegaCrit.Sts2.Core.Random;

public class Base : IComparable<Base>
{
    public int Key; public int Tag;
    public virtual int CompareTo(Base other) { if (this == other) return 0; if (other == null) return 1; return Key.CompareTo(other.Key); }
}
public sealed class Derived : Base { }
public class Ref { public int Id; }

public static class Program
{
    static readonly string[] RunStreams = { "UpFront", "Shuffle", "UnknownMapPoint", "CombatCardGeneration", "CombatPotionGeneration",
        "CombatCardSelection", "CombatEnergyCosts", "CombatTargets", "MonsterAi", "Niche", "CombatOrbs", "TreasureRoomRelics" };
    static readonly string[] PlayerStreams = { "Rewards", "Shops", "Transformations" };

    static string F(float f) => BitConverter.SingleToUInt32Bits(f).ToString(CultureInfo.InvariantCulture);
    static string D(double d) => BitConverter.DoubleToUInt64Bits(d).ToString(CultureInfo.InvariantCulture);

    public static void Main(string[] args)
    {
        string outDir = args.Length > 0 ? args[0] : ".";
        Directory.CreateDirectory(outDir);
        MegaCrit.Sts2.Core.Models.ModelDb.EnsureLoaded();
        var opts = new JsonSerializerOptions { WriteIndented = false };
        // `--run-only`: regenerate only run_setup.json / rolls.json (the map goldens take about a minute).
        if (args.Contains("--run-only")) { RunGolden.Run(outDir, opts); Console.WriteLine("oracle: wrote run goldens to " + outDir); return; }
        File.WriteAllText(Path.Combine(outDir, "rng.json"), JsonSerializer.Serialize(RngGolden(), opts));
        File.WriteAllText(Path.Combine(outDir, "strings.json"), JsonSerializer.Serialize(StringGolden(), opts));
        File.WriteAllText(Path.Combine(outDir, "bcl.json"), JsonSerializer.Serialize(BclGolden(), opts));
        Extra.Run(outDir, opts);
        RunGolden.Run(outDir, opts);
        Console.WriteLine("oracle: wrote goldens to " + outDir);
    }

    static object RngGolden()
    {
        uint[] seeds = { 0u, 1u, 12345u, 0xFFFFFFFFu, (uint)StringHelper.GetDeterministicHashCode("ABCDEFGHJK"), 2868840u };
        var list = new List<object>();
        foreach (uint seed in seeds)
        {
            var o = new Dictionary<string, object> { ["seed"] = seed };
            { var r = new Rng(seed); o["next_int_max"] = Enumerable.Range(0, 24).Select(_ => r.NextInt()).ToArray(); }
            { var r = new Rng(seed); o["next_int_7"] = Enumerable.Range(0, 24).Select(_ => r.NextInt(7)).ToArray(); }
            { var r = new Rng(seed); o["next_int_range_m5_100"] = Enumerable.Range(0, 24).Select(_ => r.NextInt(-5, 100)).ToArray(); }
            { var r = new Rng(seed); o["next_int_range_wide"] = Enumerable.Range(0, 8).Select(_ => r.NextInt(int.MinValue, int.MaxValue)).ToArray(); }
            { var r = new Rng(seed); o["next_bool"] = Enumerable.Range(0, 32).Select(_ => r.NextBool()).ToArray(); }
            { var r = new Rng(seed); o["next_float_1"] = Enumerable.Range(0, 24).Select(_ => F(r.NextFloat())).ToArray(); }
            { var r = new Rng(seed); o["next_float_095_105"] = Enumerable.Range(0, 24).Select(_ => F(r.NextFloat(0.95f, 1.05f))).ToArray(); }
            { var r = new Rng(seed); o["next_double"] = Enumerable.Range(0, 24).Select(_ => D(r.NextDouble())).ToArray(); }
            { var r = new Rng(seed); o["next_uint"] = Enumerable.Range(0, 12).Select(_ => r.NextUnsignedInt(3u, 4000000000u)).ToArray(); }
            { var r = new Rng(seed); o["gauss_7_1_6_7"] = Enumerable.Range(0, 64).Select(_ => r.NextGaussianInt(7, 1, 6, 7)).ToArray(); o["gauss_7_1_6_7_counter"] = r.Counter; }
            { var r = new Rng(seed); o["gauss_12_1_10_14"] = Enumerable.Range(0, 64).Select(_ => r.NextGaussianInt(12, 1, 10, 14)).ToArray(); o["gauss_12_1_10_14_counter"] = r.Counter; }
            { var r = new Rng(seed); o["gauss_6_1_6_7"] = Enumerable.Range(0, 64).Select(_ => r.NextGaussianInt(6, 1, 6, 7)).ToArray(); o["gauss_6_1_6_7_counter"] = r.Counter; }
            { var r = new Rng(seed); var l = Enumerable.Range(0, 40).ToList(); r.Shuffle(l); o["shuffle40"] = l.ToArray(); }
            { var r = new Rng(seed); var l = Enumerable.Range(0, 40).ToList(); l.UnstableShuffle(r); o["unstable_shuffle40"] = l.ToArray(); }
            { var r = new Rng(seed); var l = new List<int> { 5, 3, 9, 1, 1, 8, 2, 7, 3, 0, 6, 4 }; l.StableShuffle(r); o["stable_shuffle"] = l.ToArray(); }
            { var r = new Rng(seed); var items = new[] { 0, 1, 2, 3, 4 }; var w = new[] { 0.4f, 0.6f, 1f, 0.25f, 2f };
              o["weighted"] = Enumerable.Range(0, 32).Select(_ => r.WeightedNextItem(items, i => w[i])).ToArray(); }
            { var r = new Rng(seed); var bag = new GrabBag<int>(); for (int i = 0; i < 9; i++) bag.Add(i, 1.0);
              var res = new List<int>(); for (int i = 0; i < 9; i++) res.Add(bag.GrabAndRemove(r, x => x % 2 == (i % 2) || i > 5)); o["grabbag"] = res.ToArray(); o["grabbag_counter"] = r.Counter; }
            { var r = new Rng(seed, 17); o["ff17"] = r.NextInt(1000); }
            list.Add(o);
        }
        // Mass gaussian check for libm parity: many draws, summarized + first values.
        var mass = new List<int>();
        var mr = new Rng(424242u);
        for (int i = 0; i < 200000; i++) mass.Add(mr.NextGaussianInt(12, 1, 10, 14));
        long h = 1469598103934665603L;
        foreach (int v in mass) { h ^= v; h *= 1099511628211L; }
        string[] seedStrings = { "ABCDEFGHJK", "0000000000", "1", "", "ZZZZZZZZZZ", "7K2MPQ9XA4", "STS2RL0001" };
        var streams = new List<object>();
        foreach (string s in seedStrings)
        {
            uint seed = (uint)StringHelper.GetDeterministicHashCode(s);
            var o = new Dictionary<string, object> { ["seed_string"] = s, ["seed"] = seed };
            foreach (string n in RunStreams.Concat(PlayerStreams))
            {
                var r = new Rng(seed, StringHelper.SnakeCase(n));
                o[StringHelper.SnakeCase(n)] = new object[] { r.Seed, r.NextInt(1000000), r.NextInt(1000000), r.NextInt(1000000) };
            }
            { var r = new Rng(seed, "act_selection"); o["act_selection"] = new object[] { r.Seed, r.NextInt(1000000) }; }
            { var r = new Rng(seed, "act_1_map"); o["act_1_map"] = new object[] { r.Seed, r.NextInt(1000000) }; }
            streams.Add(o);
        }
        return new Dictionary<string, object> { ["per_seed"] = list, ["gauss_mass_fnv"] = h.ToString(), ["gauss_mass_counter"] = mr.Counter, ["streams"] = streams };
    }

    static object StringGolden()
    {
        string[] hashInputs = { "", "a", "ab", "abc", "ABCDEFGHJK", "up_front", "act_selection", "act_1_map", "BASH", "THE_SCYTHE", "Ünïcödé", "0000000000", "spoils_map" };
        string[] names = RunStreams.Concat(PlayerStreams).Concat(new[] { "Bash", "TheScythe", "BattleFriendV1", "BattleFriendV2", "TorchHeadAmalgam", "PaelsLegion", "FakeMerchant",
            "StrikeIronclad", "ABCDef", "XRay", "HP", "aB", "TheAdversaryMkOne", "Byrdpip", "IAmInvincible", "FTL", "NeowsBones", "A1B2", "DecimillipedeSegmentFront", "CCCombo", "WongosMysteryTicket", " Padded Name ", "Mr. Struggles", "Neow's Lament", "x", "X", "", "Card", "Relic", "KingsCourage", "BigGameHunter", "OneHpMonster", "TenHpMonster" }).ToArray();
        return new Dictionary<string, object>
        {
            ["hash"] = hashInputs.Select(s => new object[] { s, StringHelper.GetDeterministicHashCode(s) }).ToArray(),
            ["snake"] = names.Select(s => new object[] { s, StringHelper.SnakeCase(s) }).ToArray(),
            ["slug"] = names.Select(s => new object[] { s, StringHelper.Slugify(s) }).ToArray(),
        };
    }

    static object BclGolden()
    {
        var gen = new Rng(987654321u);
        // --- sorts ---
        var sorts = new List<object>();
        int[] sizes = { 2, 3, 4, 5, 8, 12, 15, 16, 17, 18, 20, 24, 31, 32, 33, 40, 50, 64, 65, 80, 100, 128, 150, 200, 300, 513, 1024 };
        foreach (int n in sizes)
        {
            foreach (int keyRange in new[] { 2, 4, 10, 1000 })
            {
                foreach (int pattern in new[] { 0, 1, 2 })
                {
                    int[] keys = new int[n];
                    for (int i = 0; i < n; i++)
                        keys[i] = pattern == 0 ? gen.NextInt(keyRange) : pattern == 1 ? (i * keyRange / n) : ((n - i) * keyRange / n);
                    var l1 = new List<Derived>(); for (int i = 0; i < n; i++) l1.Add(new Derived { Key = keys[i], Tag = i });
                    l1.Sort();
                    var l2 = new List<Derived>(); for (int i = 0; i < n; i++) l2.Add(new Derived { Key = keys[i], Tag = i });
                    l2.Sort((a, b) => a.Key.CompareTo(b.Key));
                    var l3 = new List<int>(keys); l3.Sort();
                    sorts.Add(new Dictionary<string, object> { ["keys"] = keys, ["icomparable"] = l1.Select(x => x.Tag).ToArray(), ["comparison"] = l2.Select(x => x.Tag).ToArray() });
                }
            }
        }
        // Killer-ish input to reach the heapsort path: many organ-pipe / sawtooth arrays.
        foreach (int n in new[] { 64, 200, 1000, 5000 })
        {
            int[] keys = new int[n];
            for (int i = 0; i < n; i++) keys[i] = (i % 2 == 0) ? i : n - i;
            var l1 = new List<Derived>(); for (int i = 0; i < n; i++) l1.Add(new Derived { Key = keys[i] / 3, Tag = i });
            l1.Sort();
            sorts.Add(new Dictionary<string, object> { ["keys"] = keys.Select(k => k / 3).ToArray(), ["icomparable"] = l1.Select(x => x.Tag).ToArray(), ["comparison"] = l1.Select(x => x.Tag).ToArray() });
        }
        // --- HashSet / Dictionary enumeration ---
        var sets = new List<object>();
        for (int t = 0; t < 60; t++)
        {
            int universe = 4 + gen.NextInt(20);
            var refs = Enumerable.Range(0, universe).Select(i => new Ref { Id = i }).ToArray();
            var hs = new HashSet<Ref>(); var hi = new HashSet<int>(); var dict = new Dictionary<int, int>();
            var ops = new List<int[]>();
            int nops = 5 + gen.NextInt(60);
            for (int k = 0; k < nops; k++)
            {
                int kind = gen.NextInt(10); int x = gen.NextInt(universe);
                if (kind < 6) { hs.Add(refs[x]); hi.Add(x * 7919 + 13); dict[x] = k; ops.Add(new[] { 0, x }); }
                else if (kind < 9) { hs.Remove(refs[x]); hi.Remove(x * 7919 + 13); dict.Remove(x); ops.Add(new[] { 1, x }); }
                else if (gen.NextInt(8) == 0) { hs.Clear(); hi.Clear(); dict.Clear(); ops.Add(new[] { 2, 0 }); }
            }
            var copy = new HashSet<Ref>(hs);
            var copyOrder = copy.Select(r => r.Id).ToArray();
            copy.Add(refs[0]); copy.Remove(refs[1 % universe]); copy.Add(new Ref { Id = 999 });
            sets.Add(new Dictionary<string, object> { ["ops"] = ops, ["hashset_ref"] = hs.Select(r => r.Id).ToArray(), ["hashset_int"] = hi.Select(v => (v - 13) / 7919).ToArray(),
                ["dict_keys"] = dict.Keys.ToArray(), ["copy_order"] = copyOrder, ["copy_after"] = copy.Select(r => r.Id).ToArray(), ["copy_second"] = 1 % universe });
        }
        // HashSet<int> built from a range then punched (SetUniqueMonsterHpValue shape).
        var hpsets = new List<object>();
        for (int t = 0; t < 30; t++)
        {
            int lo = 10 + gen.NextInt(200); int count = 1 + gen.NextInt(12);
            var set = new HashSet<int>(); for (int v = lo; v < lo + count; v++) set.Add(v);
            var rem = new List<int>(); int nrem = gen.NextInt(4);
            for (int k = 0; k < nrem; k++) { int v = lo + gen.NextInt(count); rem.Add(v); set.Remove(v); }
            hpsets.Add(new Dictionary<string, object> { ["lo"] = lo, ["count"] = count, ["removed"] = rem, ["order"] = set.ToArray() });
        }
        // --- decimal ---
        float[] floats = { 0f, 1f, 0.1f, 0.25f, 0.95f, 1.05f, 0.33333334f, 123456.79f, 1.0000001f, 0.99999994f, 16777216f, 3.1415927f, 1e-5f, 0.0149f, 0.125f, 0.37f, 0.4f,
            0.03f, 0.005f, 1234567.9f, 9999999.5f, 0.75f, 2.5f, 0.5f, 7.4999995f, 1.15f, 0.85f, 49.999996f, -0.3f, 1e10f, 123456789f, 0.000123456789f };
        var rf = new Rng(5u);
        var fl = new List<float>(floats); for (int i = 0; i < 400; i++) fl.Add(rf.NextFloat()); for (int i = 0; i < 200; i++) fl.Add(rf.NextFloat(0f, 500f));
        var decFromFloat = fl.Select(f => new[] { F(f), ((decimal)f).ToString(CultureInfo.InvariantCulture) }).ToArray();
        var decOps = new List<string[]>();
        decimal[] ds = { 1m, 3m, 7m, 10m, 0.75m, 1.5m, 1.25m, 0.5m, 2m, 100m, 33m, 0.1m, 1.15m, 13m, 99m, 6m, 0.3m };
        foreach (decimal a in ds) foreach (decimal b in ds)
            decOps.Add(new[] { a.ToString(CultureInfo.InvariantCulture), b.ToString(CultureInfo.InvariantCulture), (a * b).ToString(CultureInfo.InvariantCulture), (a / b).ToString(CultureInfo.InvariantCulture),
                ((int)(a * b / 3m)).ToString(), ((int)(a / b * 1.5m * 0.75m)).ToString(), Math.Floor(a / b).ToString(CultureInfo.InvariantCulture), Math.Ceiling(a / b).ToString(CultureInfo.InvariantCulture),
                Math.Round(a / b).ToString(CultureInfo.InvariantCulture), ((float)(a / b)).ToString("R", CultureInfo.InvariantCulture) == "" ? "" : F((float)(a / b)), D((double)(a / b)) });
        // --- rounding ---
        double[] rd = { 0.5, 1.5, 2.5, -0.5, -1.5, 2.4999999, 2.5000001, 7.5, 8.5, 1e15 + 0.5, 0.49999999999999994, 123.456, -2.5, 3.5, 4.5 };
        var rounds = rd.Select(x => new[] { D(x), D(Math.Round(x)), F(MathF.Round((float)x)), ((int)x).ToString(), ((int)Math.Round((float)x * 1.6f)).ToString() }).ToArray();
        // --- float sums / f32 arithmetic ---
        var sums = new List<object>();
        for (int t = 0; t < 40; t++)
        {
            int n = 1 + gen.NextInt(8); var w = new float[n]; for (int i = 0; i < n; i++) w[i] = gen.NextFloat(0f, 3f);
            float manual = 0f; foreach (float v in w) manual += v;
            sums.Add(new Dictionary<string, object> { ["w"] = w.Select(F).ToArray(), ["linq_sum"] = F(w.Sum()), ["linq_sum_selector"] = F(w.Sum(x => x)), ["manual_sum"] = F(manual) });
        }
        return new Dictionary<string, object> { ["sorts"] = sorts, ["sets"] = sets, ["hpsets"] = hpsets, ["dec_from_float"] = decFromFloat, ["dec_ops"] = decOps, ["rounds"] = rounds, ["sums"] = sums };
    }
}
