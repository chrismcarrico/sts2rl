// PORT-STATUS: done
//! `DenseVegetation` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/DenseVegetation.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class DenseVegetation : EventModel
// {
//     public override bool IsShared => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new GoldVar(0),
//         new HealVar(0m),
//         new HpLossVar(8m)
//     });
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue = Rng.NextInt(61, 100);
//         DynamicVars.Heal.BaseValue = ((Owner != null) ? HealRestSiteOption.GetHealAmount(Owner) : 0m);
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.Players.Count == 1)
//         {
//             return true;
//         }
//         foreach (Player player in runState.Players)
//         {
//             if ((decimal)player.Creature.CurrentHp <= DynamicVars.HpLoss.BaseValue)
//             {
//                 return false;
//             }
//         }
//         return true;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, TrudgeOn, "DENSE_VEGETATION.pages.INITIAL.options.TRUDGE_ON").ThatDoesDamage(DynamicVars.HpLoss.BaseValue),
//             new EventOption(this, Rest, "DENSE_VEGETATION.pages.INITIAL.options.REST")
//         });
//     }
//     private async Task TrudgeOn()
//     {
//         Control container = NEventRoom.Instance?.VfxContainer;
//         if (LocalContext.IsMe(Owner) && container != null)
//         {
//             for (int i = 0; i < 3; i++)
//             {
//                 Vector2 vector = new Vector2(container.Size.X * 0.25f, container.Size.Y * 0.6f);
//                 Vector2 vector2 = new Vector2(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-100f, 100f), MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat(-200f, 200f));
//                 Node2D node2D = VfxCmd.PlayNonCombatVfx(container, vector + vector2, "vfx/vfx_attack_slash");
//                 Node2D node2D2 = VfxCmd.PlayNonCombatVfx(container, vector + vector2, "vfx/events/dense_vegetation_slice_vfx");
//                 NDebugAudioManager.Instance.Play("slash_attack.mp3", 0.8f, PitchVariance.Medium);
//                 node2D.RotationDegrees = (0f - MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat()) * 180f;
//                 node2D2.RotationDegrees = (0f - MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextFloat()) * 180f;
//                 await Cmd.CustomScaledWait(0.2f, 0.4f);
//             }
//         }
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         SetEventFinished(L10NLookup("DENSE_VEGETATION.pages.TRUDGE_ON.description"));
//     }
//     private async Task Rest()
//     {
//         await PlayerCmd.MimicRestSiteHeal(Owner, playSfx: false);
//         if (LocalContext.IsMe(Owner))
//         {
//             int restHandle = NDebugAudioManager.Instance.Play("sleep.tres", 0.8f);
//             await Cmd.CustomScaledWait(0.7f, 1.5f);
//             NDebugAudioManager.Instance.Stop(restHandle);
//             NDebugAudioManager.Instance.Play("hiss.mp3", 0.8f, PitchVariance.Large);
//             NGame.Instance.ScreenRumble(ShakeStrength.Medium, ShakeDuration.Normal, RumbleStyle.Rumble);
//         }
//         SetEventState(L10NLookup("DENSE_VEGETATION.pages.REST.description"), new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, Fight, "DENSE_VEGETATION.pages.REST.options.FIGHT")));
//     }
//     private Task Fight()
//     {
//         EnterCombatWithoutExitingEvent<DenseVegetationEventEncounter>(Array.Empty<Reward>(), shouldResumeAfterCombat: false);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DenseVegetation;

impl EventBehavior for DenseVegetation {
    // MP: `IsShared => true`.
    fn is_shared(&self) -> bool {
        true
    }
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        event::set_var(cx.g, "HpLoss", dec!(8));
        let gold = event::with_rng(cx, |r| r.next_int_range(61, 100));
        event::set_var(cx.g, "Gold", Dec::from_i32(gold));
        let heal = rest::heal_amount(cx.g, me);
        event::set_var(cx.g, "Heal", heal);
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `if (runState.Players.Count == 1) return true;`
        if g.players.len() == 1 {
            return true;
        }
        // MP: `foreach (Player player in runState.Players) if (CurrentHp <= HpLoss) return false;`
        // (`HpLoss` of the canonical event: 8.)
        g.player_ids().all(|p| Dec::from_i32(g.creature(p.creature()).hp) > dec!(8))
    }

    // MP: `IsShared => true`: one event for the party; its logic runs for the owner (`Owner`).
    // MP-OK: `LocalContext.IsMe(Owner)` guards slash VFX and sounds only (TrudgeOn).
    // MP-OK: `LocalContext.IsMe(Owner)` guards rest sounds and screen rumble only (Rest).
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("DENSE_VEGETATION.pages.INITIAL.options.TRUDGE_ON"),
            EventOption::new("DENSE_VEGETATION.pages.INITIAL.options.REST"),
        ];
        match event::choose_option(cx, me, "DENSE_VEGETATION.pages.INITIAL.description", &options)? {
            0 => {
                // TrudgeOn
                let hp_loss = event::var(cx.g, "HpLoss");
                CreatureCmd::damage_one(cx, me.creature(), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
                let gold = event::var(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                event::finish(cx, "DENSE_VEGETATION.pages.TRUDGE_ON.description")
            }
            _ => {
                // Rest
                rest::execute_rest_site_heal(cx, me, true)?;
                event::choose_option(cx, me, "DENSE_VEGETATION.pages.REST.description", &[EventOption::new("DENSE_VEGETATION.pages.REST.options.FIGHT")])?;
                // Fight
                event::enter_combat(cx, EncounterId::DenseVegetationEventEncounter, Vec::new(), false)
            }
        }
    }
}
