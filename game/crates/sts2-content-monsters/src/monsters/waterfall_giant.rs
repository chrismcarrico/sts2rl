// PORT-STATUS: done
//! `WaterfallGiant` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/WaterfallGiant.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: MinInitialHp, MaxInitialHp, ShouldDisappearFromDoom, TakeDamageSfxType, HasDeathSfx, ShouldFadeAfterDeath, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class WaterfallGiant : MonsterModel
// {
//     private const string _siphonMove = "SIPHON_MOVE";
//     private const string _waterfallGiantTrackName = "waterfall_giant_progress";
//     private const int _endCombatBgmFlag = 5;
//     private const int _maxIntensityBgmFlag = 2;
//     private const int _increaseIntensityBgmFlag = 1;
//     private const int _increaseIntensityAmbienceFlag = 1;
//     private const int _maxIntensityAmbienceFlag = 3;
//     private const int _endAmbienceFlag = 2;
//     private int _currentPressureGunDamage;
//     private int _steamEruptionDamage;
//     private MoveState _aboutToBlowState;
//     private bool _isAboutToBlow;
//     private int _pressureBuildupIdx;
//     private const int _maxPressureBuildup = 6;
//     private const string _attackBuffTrigger = "AttackBuff";
//     private const string _attackDebuffTrigger = "AttackDebuff";
//     private const string _healTrigger = "Heal";
//     private const string _eruptTrigger = "Erupt";
//     private const string _attackKickSfx = "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_kick";
//     private const string _attackStompSfx = "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_stomp";
//     private const string _eruptionSfx = "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_eruption";
//     private const string _knockoutSfx = "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_knockout";
//     private const string _ambientSfx = "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_ambient";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 250, 240);
//     public override int MaxInitialHp => MinInitialHp;
//     public int SiphonHeal => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 15, 10);
//     private int PressurizeAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 20, 15);
//     private int StompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 15);
//     private int RamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     private int PressureUpDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 13);
//     private int BasePressureGunDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 23, 20);
//     public override bool ShouldDisappearFromDoom => !Creature.HasPower<SteamEruptionPower>();
//     private int PressureGunIncrease => 5;
//     private int CurrentPressureGunDamage
//     {
//         get
//         {
//             return _currentPressureGunDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _currentPressureGunDamage = value;
//         }
//     }
//     private int SteamEruptionDamage
//     {
//         get
//         {
//             return _steamEruptionDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _steamEruptionDamage = value;
//         }
//     }
//     private MoveState AboutToBlowState
//     {
//         get
//         {
//             return _aboutToBlowState;
//         }
//         set
//         {
//             AssertMutable();
//             _aboutToBlowState = value;
//         }
//     }
//     private bool IsAboutToBlow
//     {
//         get
//         {
//             return _isAboutToBlow;
//         }
//         set
//         {
//             AssertMutable();
//             _isAboutToBlow = value;
//         }
//     }
//     private int PressureBuildupIdx
//     {
//         get
//         {
//             return _pressureBuildupIdx;
//         }
//         set
//         {
//             AssertMutable();
//             _pressureBuildupIdx = value;
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override bool HasDeathSfx => false;
//     public override bool ShouldFadeAfterDeath => PressureBuildupIdx == 0;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         CurrentPressureGunDamage = BasePressureGunDamage;
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_ambient", "waterfall_giant_sfx", 2f);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (Creature.HasPower<SteamEruptionPower>())
//         {
//             return Task.CompletedTask;
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter("waterfall_giant_progress", 5f);
//         StopAmbientSfx();
//         return Task.CompletedTask;
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         StopAmbientSfx();
//     }
//     private void StopAmbientSfx()
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_ambient");
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("PRESSURIZE_MOVE", PressurizeMove, new BuffIntent());
//         MoveState moveState2 = new MoveState("STOMP_MOVE", StompMove, new SingleAttackIntent(StompDamage), new DebuffIntent(), new BuffIntent());
//         MoveState moveState3 = new MoveState("RAM_MOVE", RamMove, new SingleAttackIntent(RamDamage), new BuffIntent());
//         MoveState moveState4 = new MoveState("SIPHON_MOVE", SiphonMove, new HealIntent(), new BuffIntent());
//         MoveState moveState5 = new MoveState("PRESSURE_GUN_MOVE", PressureGunMove, new SingleAttackIntent(() => CurrentPressureGunDamage), new BuffIntent());
//         MoveState moveState6 = new MoveState("PRESSURE_UP_MOVE", PressureUpMove, new SingleAttackIntent(PressureUpDamage), new BuffIntent());
//         AboutToBlowState = new MoveState("ABOUT_TO_BLOW_MOVE", AboutToBlowMove, new StunIntent())
//         {
//             MustPerformOnceBeforeTransitioning = true
//         };
//         MoveState moveState7 = new MoveState("EXPLODE_MOVE", ExplodeMove, new DeathBlowIntent(() => SteamEruptionDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState6;
//         moveState6.FollowUpState = moveState2;
//         AboutToBlowState.FollowUpState = moveState7;
//         moveState7.FollowUpState = moveState7;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         list.Add(moveState6);
//         list.Add(moveState7);
//         list.Add(AboutToBlowState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task PressurizeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_eruption");
//         await CreatureCmd.TriggerAnim(Creature, "Heal", 0.8f);
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, PressurizeAmount, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task PressureUpMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PressureUpDamage).FromMonster(this).WithAttackerAnim("AttackBuff", 0.15f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_stomp")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task StompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(StompDamage).FromMonster(this).WithAttackerAnim("AttackDebuff", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_stomp")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task RamMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(RamDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_kick")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task SiphonMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_eruption");
//         await CreatureCmd.TriggerAnim(Creature, "Heal", 0.8f);
//         await CreatureCmd.Heal(Creature, SiphonHeal * Creature.CombatState.Players.Count);
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task PressureGunMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(CurrentPressureGunDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_attack_kick")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         CurrentPressureGunDamage += PressureGunIncrease;
//         await PowerCmd.Apply<SteamEruptionPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task AboutToBlowMove(IReadOnlyList<Creature> targets)
//     {
//         SteamEruptionDamage = Creature.GetPowerAmount<SteamEruptionPower>();
//         await PowerCmd.Remove<SteamEruptionPower>(Creature);
//         PressureBuildupIdx = 6;
//         IncrementBuildUpAnimationTrack();
//     }
//     private async Task ExplodeMove(IReadOnlyList<Creature> targets)
//     {
//         StopAmbientSfx();
//         await DamageCmd.Attack(SteamEruptionDamage).FromMonster(this).WithAttackerAnim("Erupt", 0.1f)
//             .WithAttackerFx(null, DeathSfx)
//             .Execute(null);
//         await CreatureCmd.Kill(Creature);
//         NRunMusicController.Instance?.UpdateMusicParameter("waterfall_giant_progress", 5f);
//     }
//     public async Task TriggerAboutToBlowState()
//     {
//         IsAboutToBlow = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_knockout");
//         await CreatureCmd.SetMaxAndCurrentHp(Creature, 999999999m);
//         Creature.HpDisplay = HpDisplay.InfiniteWithoutNumbers;
//         SetMoveImmediate(AboutToBlowState, forceTransition: true);
//         if (CombatState.IsLiveCombat())
//         {
//             NRunMusicController.Instance?.UpdateMusicParameter("waterfall_giant_progress", 2f);
//             SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_ambient", "waterfall_giant_sfx", 3f);
//         }
//     }
//     private void IncrementBuildUpAnimationTrack()
//     {
//         if (TestMode.IsOff)
//         {
//             if (CombatState.IsLiveCombat())
//             {
//                 NRunMusicController.Instance?.UpdateMusicParameter("waterfall_giant_progress", 1f);
//                 SfxCmd.SetParam("event:/sfx/enemy/enemy_attacks/waterfall_giant/waterfall_giant_ambient", "waterfall_giant_sfx", 1f);
//             }
//             PressureBuildupIdx++;
//             int value = Mathf.FloorToInt((float)PressureBuildupIdx * 0.5f);
//             value = Mathf.Clamp(value, 1, 3);
//             Creature.GetCreatureNode()?.SpineAnimation.SetAnimation($"_tracks/buildup{value}", loop: true, 1);
//         }
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_buff");
//         AnimState animState5 = new AnimState("attack_debuff");
//         AnimState animState6 = new AnimState("heal");
//         AnimState animState7 = new AnimState("hurt");
//         AnimState animState8 = new AnimState("die");
//         AnimState nextState = new AnimState("die_loop", isLooping: true);
//         AnimState state = new AnimState("erupt");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = animState;
//         animState7.NextState = animState;
//         animState8.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", animState8, () => !IsAboutToBlow);
//         creatureAnimator.AddAnyState("Hit", animState7, () => !IsAboutToBlow);
//         creatureAnimator.AddAnyState("AttackBuff", animState4);
//         creatureAnimator.AddAnyState("AttackDebuff", animState5);
//         creatureAnimator.AddAnyState("Heal", animState6);
//         creatureAnimator.AddAnyState("Erupt", state);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "SIPHON_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WaterfallGiant;

/// `_currentPressureGunDamage`
const CURRENT_PRESSURE_GUN_DAMAGE: usize = 0;
/// `_steamEruptionDamage`
const STEAM_ERUPTION_DAMAGE: usize = 1;
/// `_isAboutToBlow` (written by `SteamEruptionPower`, which runs `TriggerAboutToBlowState`).
pub const IS_ABOUT_TO_BLOW: usize = 2;

/// `AboutToBlowState.Id`: the move `TriggerAboutToBlowState` forces.
pub const ABOUT_TO_BLOW_MOVE: &str = "ABOUT_TO_BLOW_MOVE";

const SIPHON_HEAL: AscValue = AscValue::new(Ascension::ToughEnemies, 15, 10);
const PRESSURIZE_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 20, 15);
const STOMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 15);
const RAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
const PRESSURE_UP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 13);
const BASE_PRESSURE_GUN_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 23, 20);
const PRESSURE_GUN_INCREASE: i32 = 5;

// DROPPED(AfterDeath): music parameter and ambient SFX loop only.
// DROPPED: BeforeRemovedFromRoom / StopAmbientSfx: SFX loop.
// DROPPED: ShouldDisappearFromDoom: only read by DoomPower's death animation (PlayVfx).
// DROPPED: _pressureBuildupIdx / IncrementBuildUpAnimationTrack / ShouldFadeAfterDeath: the index is
//   only advanced under TestMode.IsOff and only picks an animation track and the death fade.
impl Hooks<CreatureId> for WaterfallGiant {}

fn current_pressure_gun_damage(g: &Game, me: CreatureId) -> i32 {
    g.monster(me).state[CURRENT_PRESSURE_GUN_DAMAGE]
}
fn steam_eruption_damage(g: &Game, me: CreatureId) -> i32 {
    g.monster(me).state[STEAM_ERUPTION_DAMAGE]
}

impl MonsterBehavior for WaterfallGiant {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let pressurize = b.mv("PRESSURIZE_MOVE", pressurize_move, vec![Intent::Buff]);
            let stomp = b.mv("STOMP_MOVE", stomp_move, vec![Intent::SingleAttack(STOMP_DAMAGE.into()), Intent::Debuff, Intent::Buff]);
            let ram = b.mv("RAM_MOVE", ram_move, vec![Intent::SingleAttack(RAM_DAMAGE.into()), Intent::Buff]);
            let siphon = b.mv("SIPHON_MOVE", siphon_move, vec![Intent::Heal, Intent::Buff]);
            let pressure_gun =
                b.mv("PRESSURE_GUN_MOVE", pressure_gun_move, vec![Intent::SingleAttack(Amt::Dyn(current_pressure_gun_damage)), Intent::Buff]);
            let pressure_up = b.mv("PRESSURE_UP_MOVE", pressure_up_move, vec![Intent::SingleAttack(PRESSURE_UP_DAMAGE.into()), Intent::Buff]);
            let about_to_blow = b.mv(ABOUT_TO_BLOW_MOVE, about_to_blow_move, vec![Intent::Stun]);
            b.must_perform_once(about_to_blow);
            let explode = b.mv("EXPLODE_MOVE", explode_move, vec![Intent::DeathBlow(Amt::Dyn(steam_eruption_damage))]);
            b.follow(pressurize, stomp);
            b.follow(stomp, ram);
            b.follow(ram, siphon);
            b.follow(siphon, pressure_gun);
            b.follow(pressure_gun, pressure_up);
            b.follow(pressure_up, stomp);
            b.follow(about_to_blow, explode);
            b.follow(explode, explode);
            b.initial(pressurize);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        cx.monster_mut(me).state[CURRENT_PRESSURE_GUN_DAMAGE] = cx.asc(BASE_PRESSURE_GUN_DAMAGE);
        Ok(())
    }
}

fn pressurize_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, Dec::from_i32(cx.asc(PRESSURIZE_AMOUNT)), Some(me), None)?;
    Ok(())
}

fn pressure_up_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(PRESSURE_UP_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn stomp_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(STOMP_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, dec!(1), Some(me), None)?;
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn ram_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(RAM_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn siphon_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    // MP: `SiphonHeal * Creature.CombatState.Players.Count`
    let players = cx.player_creatures().len() as i32;
    CreatureCmd::heal(cx, me, Dec::from_i32(cx.asc(SIPHON_HEAL) * players))?;
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn pressure_gun_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(current_pressure_gun_damage(cx.g, me))).from_monster(me).execute(cx)?;
    cx.monster_mut(me).state[CURRENT_PRESSURE_GUN_DAMAGE] += PRESSURE_GUN_INCREASE;
    PowerCmd::apply(cx, PowerId::SteamEruptionPower, me, dec!(3), Some(me), None)?;
    Ok(())
}

fn about_to_blow_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[STEAM_ERUPTION_DAMAGE] = cx.power_amount(me, PowerId::SteamEruptionPower);
    PowerCmd::remove_by_id(cx, me, PowerId::SteamEruptionPower)?;
    Ok(())
}

fn explode_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(steam_eruption_damage(cx.g, me))).from_monster(me).execute(cx)?;
    CreatureCmd::kill(cx, me, false)?;
    Ok(())
}
