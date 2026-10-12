// Golden generators for engine milestones beyond the base shims.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using MegaCrit.Sts2.Core.Helpers;
using MegaCrit.Sts2.Core.Map;
using MegaCrit.Sts2.Core.Models;
using MegaCrit.Sts2.Core.Random;

public static partial class Extra
{
    public static void Run(string outDir, JsonSerializerOptions opts)
    {
        File.WriteAllText(Path.Combine(outDir, "maps.json"), JsonSerializer.Serialize(Maps(), opts));
        File.WriteAllText(Path.Combine(outDir, "spoils_maps.json"), JsonSerializer.Serialize(SpoilsMaps(), opts));
    }

    // Full act maps: for each seed/act/ascension, every point with type, parents and children
    // (in HashSet enumeration order), plus the map rng counter at the end.
    static object Maps()
    {
        var acts = new[] { ("Overgrowth", 15, 0), ("Underdocks", 15, 0), ("Hive", 14, 1), ("Glory", 13, 2) };
        var list = new List<object>();
        var seedStrings = new List<string> { "ABCDEFGHJK", "0000000000", "7K2MPQ9XA4", "STS2RL0001", "ZZZZZZZZZZ" };
        for (int i = 0; i < 60; i++) seedStrings.Add("MAP" + i.ToString("D7"));
        foreach (string seedString in seedStrings)
        {
            uint seed = (uint)StringHelper.GetDeterministicHashCode(seedString);
            foreach (var (name, rooms, actIndex) in acts)
            {
                foreach (int asc in new[] { 0, 1, 10 })
                {
                    foreach (bool replace in new[] { false, true })
                    {
                        if (replace && asc != 0) continue;
                        bool secondBoss = asc >= 10 && actIndex == 2;
                        AscensionHelper.Level = asc;
                        var act = MapAct(name, rooms, secondBoss);
                        var rng = new Rng(seed, $"act_{actIndex + 1}_map");
                        var map = new StandardActMap(rng, act, false, replace, secondBoss);
                        list.Add(Dump(map, seedString, name, actIndex, asc, replace, secondBoss, rng.Counter));
                    }
                }
            }
        }
        return list;
    }

    // SpoilsActMap (the quest card's hourglass map) for the acts it can replace.
    static object SpoilsMaps()
    {
        var acts = new[] { ("Overgrowth", 15, 0), ("Underdocks", 15, 0), ("Hive", 14, 1), ("Glory", 13, 2) };
        var list = new List<object>();
        var seedStrings = new List<string> { "ABCDEFGHJK", "0000000000", "7K2MPQ9XA4" };
        for (int i = 0; i < 40; i++) seedStrings.Add("SPOIL" + i.ToString("D5"));
        foreach (string seedString in seedStrings)
        {
            uint seed = (uint)StringHelper.GetDeterministicHashCode(seedString);
            foreach (var (name, rooms, actIndex) in acts)
            {
                foreach (int asc in new[] { 0, 10 })
                {
                    AscensionHelper.Level = asc;
                    var rs = MegaCrit.Sts2.Core.Runs.RunState.ForMap(seedString, MapAct(name, rooms, false));
                    var map = new SpoilsActMap(rs);
                    list.Add(Dump(map, seedString, name, actIndex, asc, false, false, 0));
                }
            }
        }
        return list;
    }

    // A mutable act for map generation; a second boss only needs to exist (`ActModel.HasSecondBoss`).
    static ActModel MapAct(string name, int rooms, bool secondBoss)
    {
        var act = ModelDb.ActByName(name).ToMutable();
        if (act.BaseNumberOfRooms != rooms) throw new InvalidOperationException("room count of " + name);
        if (secondBoss) act.SetSecondBossEncounter(act.AllBossEncounters.First());
        return act;
    }

    static int[] C(MapPoint p) => new[] { p.coord.col, p.coord.row };

    static object Dump(ActMap map, string seed, string act, int actIndex, int asc, bool replace, bool secondBoss, int counter)
    {
        var pts = new List<object>();
        var all = map.GetAllMapPoints().ToList();
        all.Add(map.StartingMapPoint);
        all.Add(map.BossMapPoint);
        if (map.SecondBossMapPoint != null) all.Add(map.SecondBossMapPoint);
        foreach (var p in all)
            pts.Add(new object[] { p.coord.col, p.coord.row, (int)p.PointType, p.CanBeModified ? 1 : 0, p.parents.Select(C).ToArray(), p.Children.Select(C).ToArray() });
        return new Dictionary<string, object>
        {
            ["seed"] = seed, ["act"] = act, ["act_index"] = actIndex, ["ascension"] = asc, ["replace_treasure"] = replace, ["second_boss"] = secondBoss,
            ["rows"] = map.GetRowCount(), ["counter"] = counter, ["start_points"] = map.startMapPoints.Select(C).ToArray(), ["points"] = pts,
        };
    }
}
