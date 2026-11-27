// PORT-STATUS: done
//! `JungleMazeAdventure` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/JungleMazeAdventure.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class JungleMazeAdventure : EventModel
// {
//     private const string _soloGoldKey = "SoloGold";
//     private const string _soloHpKey = "SoloHp";
//     private const string _joinForcesGoldKey = "JoinForcesGold";
//     private static readonly List<(string, string)> _fx;
//     public override bool IsShared => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DynamicVar("SoloGold", 150m),
//         new DamageVar("SoloHp", 18m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new DynamicVar("JoinForcesGold", 50m)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, DontNeedHelp, "JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.SOLO_QUEST").ThatDoesDamage(DynamicVars["SoloHp"].BaseValue),
//             new EventOption(this, SafetyInNumbers, "JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.JOIN_FORCES")
//         });
//     }
//     public override void CalculateVars()
//     {
//         DynamicVars["SoloGold"].BaseValue += (decimal)Rng.NextFloat(-15f, 15f);
//         DynamicVars["JoinForcesGold"].BaseValue += (decimal)Rng.NextFloat(-15f, 15f);
//     }
//     private async Task DontNeedHelp()
//     {
//         List<(string, string)> shuffledFx = _fx.ToList().StableShuffle(Rng);
//         for (int i = 0; i < 3; i++)
//         {
//             Control control = NEventRoom.Instance?.VfxContainer;
//             if (LocalContext.IsMe(Owner) && control != null)
//             {
//                 VfxCmd.PlayNonCombatVfx(control, new Vector2(control.Size.X * 0.25f, control.Size.Y * 0.5f), shuffledFx[i].Item1);
//                 NDebugAudioManager.Instance.Play(shuffledFx[i].Item2);
//             }
//             if (i < 2)
//             {
//                 await Cmd.CustomScaledWait(0.25f, 0.5f);
//             }
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["SoloHp"].BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         await PlayerCmd.GainGold(DynamicVars["SoloGold"].BaseValue, Owner);
//         SetEventFinished(L10NLookup("JUNGLE_MAZE_ADVENTURE.pages.SOLO_QUEST.description"));
//     }
//     private async Task SafetyInNumbers()
//     {
//         NDebugAudioManager.Instance.Play("hey.mp3");
//         await Cmd.CustomScaledWait(0f, 0.2f);
//         await PlayerCmd.GainGold(DynamicVars["JoinForcesGold"].BaseValue, Owner);
//         SetEventFinished(L10NLookup("JUNGLE_MAZE_ADVENTURE.pages.JOIN_FORCES.description"));
//     }
//     static JungleMazeAdventure()
//     {
//         int num = 3;
//         List<(string, string)> list = new List<(string, string)>(num);
//         CollectionsMarshal.SetCount(list, num);
//         Span<(string, string)> span = CollectionsMarshal.AsSpan(list);
//         int num2 = 0;
//         span[num2] = ("vfx/vfx_attack_blunt", "blunt_attack.mp3");
//         num2++;
//         span[num2] = ("vfx/vfx_attack_slash", "slash_attack.mp3");
//         num2++;
//         span[num2] = ("vfx/vfx_heavy_blunt", "heavy_attack.mp3");
//         _fx = list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JungleMazeAdventure;

impl EventBehavior for JungleMazeAdventure {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "SoloGold", dec!(150));
        event::set_var(cx.g, "SoloHp", dec!(18));
        event::set_var(cx.g, "JoinForcesGold", dec!(50));
        // CalculateVars
        let d = Dec::from_f32(event::with_rng(cx, |r| r.next_float_range(-15.0, 15.0)));
        event::set_var(cx.g, "SoloGold", dec!(150) + d);
        let d = Dec::from_f32(event::with_rng(cx, |r| r.next_float_range(-15.0, 15.0)));
        event::set_var(cx.g, "JoinForcesGold", dec!(50) + d);
        Ok(())
    }

    // MP: `IsShared => true`: one event for the party; its logic runs for the owner.
    // MP-OK: `LocalContext.IsMe(Owner) && control != null` guards VFX and sounds only.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.SOLO_QUEST"),
            EventOption::new("JUNGLE_MAZE_ADVENTURE.pages.INITIAL.options.JOIN_FORCES"),
        ];
        match event::choose_option(cx, me, "JUNGLE_MAZE_ADVENTURE.pages.INITIAL.description", &options)? {
            0 => {
                // DontNeedHelp
                // `_fx.ToList().StableShuffle(Rng)`: the three effects are only played, but the
                // shuffle draws from the event's Rng.
                let mut shuffled_fx = [0u8, 1, 2];
                event::with_rng(cx, |r| r.shuffle(&mut shuffled_fx));
                let hp = event::var(cx.g, "SoloHp");
                CreatureCmd::damage_one(cx, me.creature(), hp, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
                let gold = event::var(cx.g, "SoloGold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                event::finish(cx, "JUNGLE_MAZE_ADVENTURE.pages.SOLO_QUEST.description")
            }
            _ => {
                // SafetyInNumbers
                let gold = event::var(cx.g, "JoinForcesGold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                event::finish(cx, "JUNGLE_MAZE_ADVENTURE.pages.JOIN_FORCES.description")
            }
        }
    }
}
