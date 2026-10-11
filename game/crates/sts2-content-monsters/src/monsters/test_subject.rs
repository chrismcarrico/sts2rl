// PORT-STATUS: done
//! `TestSubject` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TestSubject.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, TakeDamageSfxType, ShouldDisappearFromDoom, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TestSubject : MonsterModel
// {
//     private const string _biteMove = "BITE_MOVE";
//     private const string _skullBashMove = "SKULL_BASH_MOVE";
//     private const string _lacerateMove = "PHASE3_LACERATE_MOVE";
//     private const string _testSubjectCustomTrackName = "test_subject_progress";
//     private const int _baseTestSubjectNum = 8;
//     private const int _phase3LacerateRepeat = 3;
//     private const string _growthSpurtTrigger = "GrowthSpurtTrigger";
//     private const string _bigAttackTrigger = "BiteTrigger";
//     private const string _multiAttackTrigger = "MultiAttackTrigger";
//     private const string _deadTrigger = "DeadTrigger";
//     private const string _respawnTrigger = "RespawnTrigger";
//     private const string _burnTrigger = "BurnTrigger";
//     private const string _biteSfx = "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_bite";
//     private const string _slashSfx = "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_slash";
//     private const string _knockOutSfx = "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_knock_out";
//     private const string _reviveTwoHeadsSfx = "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_revive_two_heads";
//     private const string _reviveThreeHeadsSfx = "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_revive_three_heads";
//     private MoveState _deadState;
//     private int _respawns;
//     private int _extraMultiClawCount;
//     public override LocString Title
//     {
//         get
//         {
//             LocString title = base.Title;
//             title.Add("Count", SaveManager.Instance.Progress.TestSubjectKills + 8);
//             return title;
//         }
//     }
//     public override int MinInitialHp => FirstFormHp;
//     public override int MaxInitialHp => MinInitialHp;
//     public int FirstFormHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 111, 100);
//     public int SecondFormHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 212, 200);
//     public int ThirdFormHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 313, 300);
//     private int EnrageAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 22, 20);
//     private int SkullBashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int MultiClawDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     private int BaseMultiClawCount => 3;
//     private int Phase3LacerateDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 11, 10);
//     private int BigPounceDamage => 45;
//     private int BurningGrowlBurnCount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 3);
//     private int BurningGrowlStrengthGain => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     public override string DeathSfx
//     {
//         get
//         {
//             if (!IsMutable)
//             {
//                 return base.DeathSfx;
//             }
//             if (!Creature.HasPower<AdaptablePower>())
//             {
//                 return base.DeathSfx;
//             }
//             return "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_knock_out";
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     private MoveState DeadState
//     {
//         get
//         {
//             return _deadState;
//         }
//         set
//         {
//             AssertMutable();
//             _deadState = value;
//         }
//     }
//     private int Respawns
//     {
//         get
//         {
//             return _respawns;
//         }
//         set
//         {
//             AssertMutable();
//             _respawns = value;
//         }
//     }
//     private int ExtraMultiClawCount
//     {
//         get
//         {
//             return _extraMultiClawCount;
//         }
//         set
//         {
//             AssertMutable();
//             _extraMultiClawCount = value;
//         }
//     }
//     private int MultiClawTotalCount => BaseMultiClawCount + ExtraMultiClawCount;
//     public override bool ShouldDisappearFromDoom => Respawns >= 2;
//     public async Task TriggerDeadState()
//     {
//         NRunMusicController.Instance?.UpdateMusicParameter("test_subject_progress", 1f);
//         CombatState.RunState.ExtraFields.TestSubjectKills++;
//         await CreatureCmd.TriggerAnim(Creature, "DeadTrigger", 0f);
//         SetMoveImmediate(DeadState, forceTransition: true);
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<AdaptablePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         await PowerCmd.Apply<EnragePower>(new ThrowingPlayerChoiceContext(), Creature, EnrageAmount, Creature, null);
//         Creature.PowerApplied += AfterPowerApplied;
//         Creature.PowerRemoved += AfterPowerRemoved;
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         Creature.PowerApplied -= AfterPowerApplied;
//         Creature.PowerRemoved -= AfterPowerRemoved;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         DeadState = new MoveState("RESPAWN_MOVE", RespawnMove, new HealIntent(), new BuffIntent())
//         {
//             MustPerformOnceBeforeTransitioning = true
//         };
//         MoveState moveState = new MoveState("BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState2 = new MoveState("SKULL_BASH_MOVE", SkullBashMove, new SingleAttackIntent(SkullBashDamage), new DebuffIntent());
//         MoveState moveState3 = new MoveState("MULTI_CLAW_MOVE", MultiClawMove, new MultiAttackIntent(MultiClawDamage, () => MultiClawTotalCount));
//         MoveState moveState4 = new MoveState("PHASE3_LACERATE_MOVE", Phase3LacerateMove, new MultiAttackIntent(Phase3LacerateDamage, 3));
//         MoveState moveState5 = new MoveState("BIG_POUNCE", BigPounceMove, new SingleAttackIntent(BigPounceDamage));
//         MoveState moveState6 = new MoveState("BURNING_GROWL_MOVE", BurningGrowlMove, new StatusIntent(BurningGrowlBurnCount), new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("REVIVE_BRANCH");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         moveState3.FollowUpState = moveState3;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState6;
//         moveState6.FollowUpState = moveState4;
//         DeadState.FollowUpState = conditionalBranchState;
//         conditionalBranchState.AddState(moveState3, () => Respawns < 2);
//         conditionalBranchState.AddState(moveState4, () => Respawns >= 2);
//         list.Add(DeadState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         list.Add(moveState5);
//         list.Add(moveState6);
//         list.Add(conditionalBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (Creature.HasPower<AdaptablePower>())
//         {
//             return Task.CompletedTask;
//         }
//         SetColor(Colors.White);
//         NRunMusicController.Instance?.UpdateMusicParameter("test_subject_progress", 5f);
//         return Task.CompletedTask;
//     }
//     private void AfterPowerApplied(PowerModel power)
//     {
//         if (power is IntangiblePower)
//         {
//             SetColor(StsColors.halfTransparentWhite);
//         }
//     }
//     private void AfterPowerRemoved(PowerModel power)
//     {
//         if (power is IntangiblePower)
//         {
//             SetColor(Colors.White);
//         }
//     }
//     private async Task RespawnMove(IReadOnlyList<Creature> targets)
//     {
//         Respawns++;
//         NRunMusicController.Instance?.UpdateMusicParameter("test_subject_progress", 2f);
//         SfxCmd.Play((Respawns == 1) ? "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_revive_two_heads" : "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_revive_three_heads");
//         await CreatureCmd.TriggerAnim(Creature, "RespawnTrigger", 0f);
//         await Cmd.Wait(0.8f);
//         Creature.GetCreatureNode()?.SetDefaultScaleTo(1f + (float)Respawns * 0.1f, 0.1f);
//         await Cmd.Wait(1.15f);
//         if (Creature.CombatState != null)
//         {
//             Creature.GetPower<AdaptablePower>()?.DoRevive();
//             switch (Respawns)
//             {
//             case 1:
//                 await Revive(SecondFormHp);
//                 await PowerCmd.Apply<PainfulStabsPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//                 break;
//             case 2:
//                 await Revive(ThirdFormHp);
//                 await PowerCmd.Apply<NemesisPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//                 await PowerCmd.Remove<AdaptablePower>(Creature);
//                 await PowerCmd.Remove<PainfulStabsPower>(Creature);
//                 break;
//             }
//         }
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("BiteTrigger", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_bite")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task SkullBashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SkullBashDamage).FromMonster(this).WithAttackerAnim("BiteTrigger", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_bite")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task MultiClawMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(MultiClawDamage).WithHitCount(MultiClawTotalCount).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("MultiAttackTrigger", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_slash")
//             .Execute(null);
//         ExtraMultiClawCount++;
//     }
//     private async Task Phase3LacerateMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(Phase3LacerateDamage).WithHitCount(3).FromMonster(this)
//             .OnlyPlayAnimOnce()
//             .WithAttackerAnim("MultiAttackTrigger", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_slash")
//             .Execute(null);
//     }
//     private async Task BigPounceMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BigPounceDamage).FromMonster(this).WithAttackerAnim("BiteTrigger", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/test_subject/test_subject_bite")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task BurningGrowlMove(IReadOnlyList<Creature> targets)
//     {
//         SetColor(Colors.White);
//         Creature.GetBackVfxContainer()?.AddChildSafely(NTestSubjectBurnVfx.Create());
//         await CreatureCmd.TriggerAnim(Creature, "BurnTrigger", 1.25f);
//         await CardPileCmd.AddToCombatAndPreview<Burn>(targets, PileType.Discard, BurningGrowlBurnCount, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, BurningGrowlStrengthGain, Creature, null);
//     }
//     private async Task Revive(int baseRespawnHp)
//     {
//         AssertMutable();
//         decimal scaledHp = MegaCrit.Sts2.Core.Entities.Creatures.Creature.ScaleHpForMultiplayer(baseRespawnHp, CombatState.Encounter, CombatState.Players.Count, CombatState.RunState.CurrentActIndex);
//         await CreatureCmd.SetMaxHp(Creature, scaledHp);
//         await CreatureCmd.Heal(Creature, scaledHp);
//     }
//     private void SetColor(Color color)
//     {
//         (NCombatRoom.Instance?.GetCreatureNode(Creature))?.GetSpecialNode<CanvasGroup>("%CanvasGroup")?.SetSelfModulate(color);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop1", isLooping: true);
//         AnimState animState2 = new AnimState("hurt1");
//         AnimState animState3 = new AnimState("attack_double1");
//         AnimState animState4 = new AnimState("attack_big1");
//         AnimState animState5 = new AnimState("heal1");
//         AnimState animState6 = new AnimState("knockout1");
//         AnimState nextState = new AnimState("knocked_out_loop1", isLooping: true);
//         AnimState animState7 = new AnimState("regenerate1")
//         {
//             BoundsContainer = "RespawnBounds1"
//         };
//         AnimState nextState2 = new AnimState("idle_loop2", isLooping: true);
//         AnimState animState8 = new AnimState("hurt2");
//         AnimState animState9 = new AnimState("attack_double2");
//         AnimState animState10 = new AnimState("attack_big2");
//         AnimState animState11 = new AnimState("heal2");
//         AnimState animState12 = new AnimState("knockout2");
//         AnimState nextState3 = new AnimState("knocked_out_loop2", isLooping: true);
//         AnimState animState13 = new AnimState("regenerate2")
//         {
//             BoundsContainer = "RespawnBounds2"
//         };
//         AnimState nextState4 = new AnimState("idle_loop3", isLooping: true);
//         AnimState animState14 = new AnimState("hurt3");
//         AnimState animState15 = new AnimState("attack_double3");
//         AnimState animState16 = new AnimState("attack_big3");
//         AnimState animState17 = new AnimState("burn");
//         AnimState animState18 = new AnimState("heal3");
//         AnimState state = new AnimState("die");
//         animState5.NextState = animState;
//         animState4.NextState = animState;
//         animState3.NextState = animState;
//         animState2.NextState = animState;
//         animState6.NextState = nextState;
//         animState7.NextState = nextState2;
//         animState11.NextState = nextState2;
//         animState10.NextState = nextState2;
//         animState9.NextState = nextState2;
//         animState8.NextState = nextState2;
//         animState12.NextState = nextState3;
//         animState13.NextState = nextState4;
//         animState18.NextState = nextState4;
//         animState16.NextState = nextState4;
//         animState15.NextState = nextState4;
//         animState17.NextState = nextState4;
//         animState14.NextState = nextState4;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Hit", animState2, () => Respawns == 0);
//         creatureAnimator.AddAnyState("BiteTrigger", animState4, () => Respawns == 0);
//         creatureAnimator.AddAnyState("MultiAttackTrigger", animState3, () => Respawns == 0);
//         creatureAnimator.AddAnyState("GrowthSpurtTrigger", animState5, () => Respawns == 0);
//         creatureAnimator.AddAnyState("DeadTrigger", animState6, () => Respawns == 0);
//         creatureAnimator.AddAnyState("RespawnTrigger", animState7, () => Respawns == 1);
//         creatureAnimator.AddAnyState("Hit", animState8, () => Respawns == 1);
//         creatureAnimator.AddAnyState("BiteTrigger", animState10, () => Respawns == 1);
//         creatureAnimator.AddAnyState("MultiAttackTrigger", animState9, () => Respawns == 1);
//         creatureAnimator.AddAnyState("GrowthSpurtTrigger", animState11, () => Respawns == 1);
//         creatureAnimator.AddAnyState("DeadTrigger", animState12, () => Respawns == 1);
//         creatureAnimator.AddAnyState("RespawnTrigger", animState13, () => Respawns >= 2);
//         creatureAnimator.AddAnyState("Hit", animState14, () => Respawns >= 2);
//         creatureAnimator.AddAnyState("BiteTrigger", animState16, () => Respawns >= 2);
//         creatureAnimator.AddAnyState("MultiAttackTrigger", animState15, () => Respawns >= 2);
//         creatureAnimator.AddAnyState("GrowthSpurtTrigger", animState18, () => Respawns >= 2);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("BurnTrigger", animState17);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         if (moveStateId != "BITE_MOVE" && moveStateId != "SKULL_BASH_MOVE")
//         {
//             return moveStateId != "PHASE3_LACERATE_MOVE";
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct TestSubject;

/// `_respawns`
pub const RESPAWNS: usize = 0;
/// `_extraMultiClawCount`
const EXTRA_MULTI_CLAW_COUNT: usize = 1;

/// `DeadState`'s id (`AdaptablePower` forces this move through `TriggerDeadState()`).
pub const RESPAWN_MOVE: &str = "RESPAWN_MOVE";
/// `AdaptablePower`'s `Data.isReviving` slot (`DoRevive()` clears it).
const ADAPTABLE_IS_REVIVING: usize = 0;

const PHASE3_LACERATE_REPEAT: i32 = 3;
pub const FIRST_FORM_HP: AscValue = AscValue::new(Ascension::ToughEnemies, 111, 100);
pub const SECOND_FORM_HP: AscValue = AscValue::new(Ascension::ToughEnemies, 212, 200);
pub const THIRD_FORM_HP: AscValue = AscValue::new(Ascension::ToughEnemies, 313, 300);
const ENRAGE_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);
const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 22, 20);
const SKULL_BASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const MULTI_CLAW_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
const BASE_MULTI_CLAW_COUNT: i32 = 3;
const PHASE3_LACERATE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 11, 10);
const BIG_POUNCE_DAMAGE: i32 = 45;
const BURNING_GROWL_BURN_COUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 3);
const BURNING_GROWL_STRENGTH_GAIN: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

hooks! { impl Hooks<CreatureId> for TestSubject {
    // DROPPED(AfterDeath): only resets the sprite colour and a music parameter.
}}

/// `MultiClawTotalCount`
fn multi_claw_total_count(g: &Game, me: CreatureId) -> i32 {
    BASE_MULTI_CLAW_COUNT + g.monster(me).state[EXTRA_MULTI_CLAW_COUNT]
}
fn respawns_under_two(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[RESPAWNS] < 2
}
fn respawns_two_or_more(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[RESPAWNS] >= 2
}

/// `StatusIntent(BurningGrowlBurnCount)` is an ascension value; the intent holds a plain count.
fn build(b: &mut GraphBuilder, burn_count: i32) {
    let dead = b.mv(RESPAWN_MOVE, respawn_move, vec![Intent::Heal, Intent::Buff]);
    b.must_perform_once(dead);
    let bite = b.mv("BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
    let skull_bash = b.mv("SKULL_BASH_MOVE", skull_bash_move, vec![Intent::SingleAttack(SKULL_BASH_DAMAGE.into()), Intent::Debuff]);
    let multi_claw = b.mv("MULTI_CLAW_MOVE", multi_claw_move, vec![Intent::MultiAttack(MULTI_CLAW_DAMAGE.into(), Amt::Dyn(multi_claw_total_count))]);
    let lacerate = b.mv("PHASE3_LACERATE_MOVE", phase3_lacerate_move, vec![Intent::MultiAttack(PHASE3_LACERATE_DAMAGE.into(), PHASE3_LACERATE_REPEAT.into())]);
    let big_pounce = b.mv("BIG_POUNCE", big_pounce_move, vec![Intent::SingleAttack(BIG_POUNCE_DAMAGE.into())]);
    let burning_growl = b.mv("BURNING_GROWL_MOVE", burning_growl_move, vec![Intent::Status(burn_count), Intent::Buff]);
    let revive_branch = b.conditional("REVIVE_BRANCH");
    b.follow(bite, skull_bash);
    b.follow(skull_bash, bite);
    b.follow(multi_claw, multi_claw);
    b.follow(lacerate, big_pounce);
    b.follow(big_pounce, burning_growl);
    b.follow(burning_growl, lacerate);
    b.follow(dead, revive_branch);
    b.cond(revive_branch, multi_claw, respawns_under_two);
    b.cond(revive_branch, lacerate, respawns_two_or_more);
    b.initial(bite);
}

impl MonsterBehavior for TestSubject {
    fn graph(&self, g: &Game, _me: CreatureId) -> &'static MoveGraph {
        if g.has_ascension(Ascension::DeadlyEnemies) {
            graph!(|b| { build(b, 5) })
        } else {
            graph!(|b| { build(b, 3) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::AdaptablePower, me, Dec::ONE, Some(me), None)?;
        PowerCmd::apply(cx, PowerId::EnragePower, me, Dec::from_i32(cx.asc(ENRAGE_AMOUNT)), Some(me), None)?;
        // DROPPED: Creature.PowerApplied / PowerRemoved handlers (sprite colour while Intangible).
        Ok(())
    }

    // DROPPED: ShouldDisappearFromDoom (`Respawns >= 2`): only read by DoomPower's VFX; the engine never reads it
    // and the trait method has no access to the instance (see the notes).
}

fn respawn_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[RESPAWNS] += 1;
    if cx.creature(me).in_combat {
        // Creature.GetPower<AdaptablePower>()?.DoRevive()
        if let Some(p) = cx.get_power(me, PowerId::AdaptablePower) {
            cx.power_mut(p).data[ADAPTABLE_IS_REVIVING] = 0;
        }
        match cx.monster(me).state[RESPAWNS] {
            1 => {
                revive(cx, me, cx.asc(SECOND_FORM_HP))?;
                PowerCmd::apply(cx, PowerId::PainfulStabsPower, me, Dec::ONE, Some(me), None)?;
            }
            2 => {
                revive(cx, me, cx.asc(THIRD_FORM_HP))?;
                PowerCmd::apply(cx, PowerId::NemesisPower, me, Dec::ONE, Some(me), None)?;
                PowerCmd::remove_by_id(cx, me, PowerId::AdaptablePower)?;
                PowerCmd::remove_by_id(cx, me, PowerId::PainfulStabsPower)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(BITE_DAMAGE))
}

fn skull_bash_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SKULL_BASH_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::ONE, Some(me), None)?;
    Ok(())
}

fn multi_claw_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(MULTI_CLAW_DAMAGE), multi_claw_total_count(cx.g, me))?;
    cx.monster_mut(me).state[EXTRA_MULTI_CLAW_COUNT] += 1;
    Ok(())
}

fn phase3_lacerate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PHASE3_LACERATE_DAMAGE), PHASE3_LACERATE_REPEAT)
}

fn big_pounce_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, BIG_POUNCE_DAMAGE)
}

fn burning_growl_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CardPileCmd::add_to_combat_and_preview(cx, CardId::Burn, PileType::Discard, cx.asc(BURNING_GROWL_BURN_COUNT), false, CardPilePosition::Bottom)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(BURNING_GROWL_STRENGTH_GAIN)), Some(me), None)?;
    Ok(())
}

/// `Revive(baseRespawnHp)`: `ScaleHpForMultiplayer` is the identity for one player.
fn revive(cx: &mut Cx, me: CreatureId, base_respawn_hp: i32) -> R {
    let scaled_hp = Dec::from_i32(base_respawn_hp);
    CreatureCmd::set_max_hp(cx, me, scaled_hp)?;
    CreatureCmd::heal(cx, me, scaled_hp)?;
    Ok(())
}
