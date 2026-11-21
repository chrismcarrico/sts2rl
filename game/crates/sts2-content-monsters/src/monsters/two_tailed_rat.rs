// PORT-STATUS: done
//! `TwoTailedRat` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TwoTailedRat.cs`
//
// Other overrides: DeathSfx, HurtSfx, MinInitialHp, MaxInitialHp, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TwoTailedRat : MonsterModel
// {
//     private const string _attackHandsSfx = "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_attack_hands";
//     private const string _summonSfx = "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_summon";
//     private const string _attackBite = "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_attack_bite";
//     private static readonly string[] _barnacleOptions = new string[3] { "barnacle1", "barnacle1", "barnacle3" };
//     private static readonly string[] _headOptions = new string[3] { "head1", "head2", "head3" };
//     private const string _callForBackupMoveId = "CALL_FOR_BACKUP_MOVE";
//     private const float _callForBackupChance = 0.75f;
//     private const int _callForBackupLimit = 3;
//     private int _starterMoveIndex = -1;
//     private int _turnsUntilSummonable = 2;
//     private int _callForBackupCount;
//     private const string _summonTrigger = "Summon";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_die";
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_hurt";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 18, 17);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 22, 21);
//     private int ScratchDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int DiseaseBiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public int StarterMoveIndex
//     {
//         get
//         {
//             return _starterMoveIndex;
//         }
//         set
//         {
//             AssertMutable();
//             _starterMoveIndex = value;
//         }
//     }
//     private int TurnsUntilSummonable
//     {
//         get
//         {
//             return _turnsUntilSummonable;
//         }
//         set
//         {
//             AssertMutable();
//             _turnsUntilSummonable = value;
//         }
//     }
//     public int CallForBackupCount
//     {
//         get
//         {
//             return _callForBackupCount;
//         }
//         set
//         {
//             AssertMutable();
//             _callForBackupCount = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         MegaSkeletonDataResource data = skeleton.GetData();
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_barnacleOptions)));
//         megaSkin.AddSkin(data.FindSkin(MegaCrit.Sts2.Core.Random.Rng.Chaotic.NextItem(_headOptions)));
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("SCRATCH_MOVE", ScratchMove, new SingleAttackIntent(ScratchDamage));
//         MoveState moveState2 = new MoveState("DISEASE_BITE_MOVE", DiseaseBiteMove, new SingleAttackIntent(DiseaseBiteDamage));
//         MoveState moveState3 = new MoveState("SCREECH_MOVE", ScreechMove, new DebuffIntent());
//         MoveState moveState4 = new MoveState("CALL_FOR_BACKUP_MOVE", CallForBackup, new SummonIntent());
//         RandomBranchState randomBranchState = (RandomBranchState)(moveState4.FollowUpState = (moveState3.FollowUpState = (moveState2.FollowUpState = (moveState.FollowUpState = new RandomBranchState("RAND")))));
//         randomBranchState.AddBranch(moveState, MoveRepeatType.CannotRepeat, () => (!CanSummon()) ? 1f : (1f / 12f));
//         randomBranchState.AddBranch(moveState2, MoveRepeatType.CannotRepeat, () => (!CanSummon()) ? 1f : (1f / 12f));
//         randomBranchState.AddBranch(moveState3, 3, MoveRepeatType.CannotRepeat, () => (!CanSummon()) ? 1f : (1f / 12f));
//         randomBranchState.AddBranch(moveState4, MoveRepeatType.UseOnlyOnce, () => (!CanSummon()) ? 0f : 0.75f);
//         list.Add(randomBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState4);
//         if (StarterMoveIndex == -1)
//         {
//             return new MonsterMoveStateMachine(list, randomBranchState);
//         }
//         return new MonsterMoveStateMachine(list, (StarterMoveIndex % 3) switch
//         {
//             0 => (MonsterState)moveState,
//             1 => moveState2,
//             _ => moveState3,
//         });
//     }
//     private async Task ScratchMove(IReadOnlyList<Creature> targets)
//     {
//         TurnsUntilSummonable--;
//         await DamageCmd.Attack(ScratchDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_attack_hands")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task DiseaseBiteMove(IReadOnlyList<Creature> targets)
//     {
//         TurnsUntilSummonable--;
//         await DamageCmd.Attack(DiseaseBiteDamage).FromMonster(this).WithAttackerAnim("Attack", 0.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_attack_hands")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task ScreechMove(IReadOnlyList<Creature> targets)
//     {
//         TurnsUntilSummonable--;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_attack_bite");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.3f);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task CallForBackup(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/two_tail_rats/two_tail_rats_summon");
//         await CreatureCmd.TriggerAnim(Creature, "Summon", 0.3f);
//         if (!CombatState.IsLiveCombat())
//         {
//             return;
//         }
//         string nextSlot = CombatState.Encounter.Slots.LastOrDefault((string s) => CombatState.Enemies.All((Creature c) => c.SlotName != s), string.Empty);
//         if (!string.IsNullOrEmpty(nextSlot))
//         {
//             await Cmd.Wait(0.5f);
//             await CreatureCmd.Add<TwoTailedRat>(CombatState, nextSlot);
//         }
//         List<TwoTailedRat> list = Creature.CombatState.Enemies.Select((Creature c) => c.Monster).OfType<TwoTailedRat>().ToList();
//         int maxCallForBackupCount = list.Max((TwoTailedRat c) => c.CallForBackupCount + 1);
//         list.ForEach((TwoTailedRat r) =>
//         {
//             r.CallForBackupCount = maxCallForBackupCount;
//         });
//     }
//     private bool CanSummon()
//     {
//         if (TurnsUntilSummonable > 0)
//         {
//             return false;
//         }
//         if (CallForBackupCount >= 3)
//         {
//             return false;
//         }
//         if (string.IsNullOrEmpty(CombatState.Encounter?.GetNextSlot(CombatState)))
//         {
//             return false;
//         }
//         List<Creature> list = (from c in Creature.CombatState.GetTeammatesOf(Creature)
//             where c != Creature
//             select c).ToList();
//         foreach (Creature item in list)
//         {
//             if (item.Monster.NextMove.Id.Equals("CALL_FOR_BACKUP_MOVE"))
//             {
//                 return false;
//             }
//         }
//         return true;
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("summon");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState3.NextState = animState;
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Summon", animState3);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TwoTailedRat;

/// `_starterMoveIndex + 1` (set by the encounter). The C# default is -1 ("start on the random
/// branch"), which is what a slot left at 0 means here; a summoned rat keeps that default.
pub const STARTER_MOVE_INDEX_PLUS_ONE: usize = 0;
/// How often `TurnsUntilSummonable--` has run: `_turnsUntilSummonable` is `2 - this`.
const TURNS_ELAPSED: usize = 2;
/// `_callForBackupCount`
const CALL_FOR_BACKUP_COUNT: usize = 3;

const CALL_FOR_BACKUP_MOVE_ID: &str = "CALL_FOR_BACKUP_MOVE";
const CALL_FOR_BACKUP_LIMIT: i32 = 3;
const INITIAL_TURNS_UNTIL_SUMMONABLE: i32 = 2;

const SCRATCH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const DISEASE_BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);

impl Hooks<CreatureId> for TwoTailedRat {}

/// `StarterMoveIndex`
fn starter_move_index(g: &Game, me: CreatureId) -> i32 {
    g.monster(me).state[STARTER_MOVE_INDEX_PLUS_ONE] - 1
}

/// `TurnsUntilSummonable`
fn turns_until_summonable(g: &Game, me: CreatureId) -> i32 {
    INITIAL_TURNS_UNTIL_SUMMONABLE - g.monster(me).state[TURNS_ELAPSED]
}

/// `CanSummon()`
fn can_summon(g: &Game, me: CreatureId) -> bool {
    if turns_until_summonable(g, me) > 0 {
        return false;
    }
    if g.monster(me).state[CALL_FOR_BACKUP_COUNT] >= CALL_FOR_BACKUP_LIMIT {
        return false;
    }
    if combat::next_free_slot(g).is_empty() {
        return false;
    }
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    let list: Vec<CreatureId> = g.teammates_of(me).into_iter().filter(|c| *c != me).collect();
    for item in list {
        let Some(m) = g.creature(item).monster.as_ref() else { continue };
        if let Some(next) = m.next_move {
            if monster::graph_of(g, item).id(next) == CALL_FOR_BACKUP_MOVE_ID {
                return false;
            }
        }
    }
    true
}

fn attack_weight(g: &Game, me: CreatureId) -> f32 {
    if !can_summon(g, me) {
        1f32
    } else {
        1f32 / 12f32
    }
}

fn summon_weight(g: &Game, me: CreatureId) -> f32 {
    if !can_summon(g, me) {
        0f32
    } else {
        0.75f32
    }
}

fn build(b: &mut GraphBuilder, starter: i32) {
    let scratch = b.mv("SCRATCH_MOVE", scratch_move, vec![Intent::SingleAttack(SCRATCH_DAMAGE.into())]);
    let disease_bite = b.mv("DISEASE_BITE_MOVE", disease_bite_move, vec![Intent::SingleAttack(DISEASE_BITE_DAMAGE.into())]);
    let screech = b.mv("SCREECH_MOVE", screech_move, vec![Intent::Debuff]);
    let call_for_backup = b.mv(CALL_FOR_BACKUP_MOVE_ID, call_for_backup, vec![Intent::Summon]);
    let rand = b.random("RAND");
    b.follow(call_for_backup, rand);
    b.follow(screech, rand);
    b.follow(disease_bite, rand);
    b.follow(scratch, rand);
    b.branch_dyn(rand, scratch, MoveRepeatType::CannotRepeat, attack_weight);
    b.branch_dyn(rand, disease_bite, MoveRepeatType::CannotRepeat, attack_weight);
    b.branch_full(rand, screech, 3, MoveRepeatType::CannotRepeat, 0, Weight::Dyn(attack_weight));
    b.branch_dyn(rand, call_for_backup, MoveRepeatType::UseOnlyOnce, summon_weight);
    b.initial(match starter {
        -1 => rand,
        0 => scratch,
        1 => disease_bite,
        _ => screech,
    });
}

impl MonsterBehavior for TwoTailedRat {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        let starter = starter_move_index(g, me);
        if starter == -1 {
            return graph!(|b| { build(b, -1) });
        }
        match starter % 3 {
            0 => graph!(|b| { build(b, 0) }),
            1 => graph!(|b| { build(b, 1) }),
            _ => graph!(|b| { build(b, 2) }),
        }
    }
}

fn scratch_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[TURNS_ELAPSED] += 1;
    DamageCmd::attack(Dec::from_i32(cx.asc(SCRATCH_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn disease_bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[TURNS_ELAPSED] += 1;
    DamageCmd::attack(Dec::from_i32(cx.asc(DISEASE_BITE_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn screech_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[TURNS_ELAPSED] += 1;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, dec!(1), Some(me), None)?;
    Ok(())
}

fn call_for_backup(cx: &mut Cx, _me: CreatureId, _targets: &[CreatureId]) -> R {
    // `CombatState.Encounter.Slots.LastOrDefault(s => Enemies.All(c => c.SlotName != s), "")`
    let slots = cx.combat().encounter.expect("CombatState.Encounter").def().slots;
    let mut next_slot = "";
    for (i, s) in slots.iter().enumerate() {
        if cx.combat().enemies.iter().all(|c| cx.creature(*c).slot != i as i8) {
            next_slot = s;
        }
    }
    if !next_slot.is_empty() {
        CreatureCmd::add(cx, MonsterId::TwoTailedRat, Some(next_slot))?;
    }
    let list: Vec<CreatureId> = cx.enemies().into_iter().filter(|c| cx.creature(*c).monster_id() == Some(MonsterId::TwoTailedRat)).collect();
    let max_call_for_backup_count = list.iter().map(|c| cx.monster(*c).state[CALL_FOR_BACKUP_COUNT] + 1).max().expect("Sequence contains no elements");
    for r in list {
        cx.monster_mut(r).state[CALL_FOR_BACKUP_COUNT] = max_call_for_backup_count;
    }
    Ok(())
}
