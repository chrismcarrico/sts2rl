// PORT-STATUS: done
//! `CorpseSlug` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/CorpseSlug.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, AttackSfx, DeathSfx, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class CorpseSlug : MonsterModel
// {
//     private const string _heavyAttackTrigger = "HeavyAttackTrigger";
//     private const string _doubleAttackTrigger = "DoubleAttackTrigger";
//     public const string devourStartTrigger = "DevourStartTrigger";
//     public const string devourEndTrigger = "DevourEndkTrigger";
//     private const string _attackLightSfx = "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_attack_light";
//     public const string ravenousSfx = "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_ravenous";
//     public const string ravenousUpSfxDouble = "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_ravenous_up_double";
//     private bool _isRavenous;
//     private int _starterMoveIdx;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 27, 25);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 29, 27);
//     private int WhipSlapDamage => 3;
//     private int WhipSlapRepeat => 2;
//     private int GlompDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int GoopFrailAmt => 2;
//     private int RavenousStr => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_attack";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_die";
//     public bool IsRavenous
//     {
//         get
//         {
//             return _isRavenous;
//         }
//         set
//         {
//             AssertMutable();
//             _isRavenous = value;
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public int StarterMoveIdx
//     {
//         get
//         {
//             return _starterMoveIdx;
//         }
//         set
//         {
//             AssertMutable();
//             _starterMoveIdx = value;
//         }
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<RavenousPower>(new ThrowingPlayerChoiceContext(), Creature, RavenousStr, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("WHIP_SLAP_MOVE", WhipSlapMove, new MultiAttackIntent(WhipSlapDamage, WhipSlapRepeat));
//         MoveState moveState2 = new MoveState("GLOMP_MOVE", GlompMove, new SingleAttackIntent(GlompDamage));
//         MoveState moveState3 = new MoveState("GOOP_MOVE", GoopMove, new DebuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, (StarterMoveIdx % 3) switch
//         {
//             0 => (MonsterState)moveState,
//             1 => moveState2,
//             _ => moveState3,
//         });
//     }
//     private async Task WhipSlapMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(WhipSlapDamage).WithHitCount(WhipSlapRepeat).FromMonster(this)
//             .WithAttackerAnim("DoubleAttackTrigger", 0.3f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/corpse_slugs/corpse_slugs_attack_light")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task GlompMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(GlompDamage).FromMonster(this).WithAttackerAnim("HeavyAttackTrigger", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task GoopMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Attack", 0.2f);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, GoopFrailAmt, Creature, null);
//     }
//     public static void EnsureCorpseSlugsStartWithDifferentMoves(IEnumerable<MonsterModel> monsters, Rng rng)
//     {
//         IEnumerable<CorpseSlug> enumerable = monsters.OfType<CorpseSlug>();
//         int num = rng.NextInt(3);
//         foreach (CorpseSlug item in enumerable)
//         {
//             item.StarterMoveIdx = num % 3;
//             num++;
//         }
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack");
//         AnimState animState3 = new AnimState("attack_heavy");
//         AnimState animState4 = new AnimState("attack_double");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState nextState = new AnimState("devour_loop", isLooping: true);
//         AnimState animState6 = new AnimState("devour_start");
//         AnimState animState7 = new AnimState("devour_end");
//         AnimState animState8 = new AnimState("hurt_devouring");
//         AnimState state2 = new AnimState("die_devouring");
//         animState3.NextState = animState;
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = nextState;
//         animState7.NextState = animState;
//         animState8.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("HeavyAttackTrigger", animState3);
//         creatureAnimator.AddAnyState("DoubleAttackTrigger", animState4);
//         creatureAnimator.AddAnyState("DevourStartTrigger", animState6, () => !_isRavenous);
//         creatureAnimator.AddAnyState("DevourEndkTrigger", animState7);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("Dead", state, () => !_isRavenous);
//         creatureAnimator.AddAnyState("Hit", animState5, () => !_isRavenous);
//         creatureAnimator.AddAnyState("Dead", state2, () => _isRavenous);
//         creatureAnimator.AddAnyState("Hit", animState8, () => _isRavenous);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CorpseSlug;

/// `_starterMoveIdx` (set by the encounter).
pub const STARTER_MOVE_IDX: usize = 0;
/// `_isRavenous` (written by `RavenousPower`; only the animator reads it).
pub const IS_RAVENOUS: usize = 2;

const WHIP_SLAP_DAMAGE: i32 = 3;
const WHIP_SLAP_REPEAT: i32 = 2;
const GLOMP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const GOOP_FRAIL_AMT: i32 = 2;
const RAVENOUS_STR: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);

impl Hooks<CreatureId> for CorpseSlug {}

fn build(b: &mut GraphBuilder, starter: i32) {
    let whip_slap = b.mv("WHIP_SLAP_MOVE", whip_slap_move, vec![Intent::MultiAttack(WHIP_SLAP_DAMAGE.into(), WHIP_SLAP_REPEAT.into())]);
    let glomp = b.mv("GLOMP_MOVE", glomp_move, vec![Intent::SingleAttack(GLOMP_DAMAGE.into())]);
    let goop = b.mv("GOOP_MOVE", goop_move, vec![Intent::Debuff]);
    b.follow(whip_slap, glomp);
    b.follow(glomp, goop);
    b.follow(goop, whip_slap);
    b.initial(match starter {
        0 => whip_slap,
        1 => glomp,
        _ => goop,
    });
}

impl MonsterBehavior for CorpseSlug {
    fn graph(&self, g: &Game, me: CreatureId) -> &'static MoveGraph {
        match g.monster(me).state[STARTER_MOVE_IDX] % 3 {
            0 => graph!(|b| { build(b, 0) }),
            1 => graph!(|b| { build(b, 1) }),
            _ => graph!(|b| { build(b, 2) }),
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::RavenousPower, me, Dec::from_i32(cx.asc(RAVENOUS_STR)), Some(me), None)?;
        Ok(())
    }
}

fn whip_slap_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(WHIP_SLAP_DAMAGE)).with_hit_count(WHIP_SLAP_REPEAT).from_monster(me).execute(cx)?;
    Ok(())
}

fn glomp_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(GLOMP_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn goop_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(GOOP_FRAIL_AMT), Some(me), None)?;
    Ok(())
}

/// `CorpseSlug.EnsureCorpseSlugsStartWithDifferentMoves(monsters, rng)`
pub fn ensure_corpse_slugs_start_with_different_moves(spawns: &mut [Spawn], rng: &mut Rng) {
    let mut num = rng.next_int(3);
    for s in spawns.iter_mut().filter(|s| s.monster == MonsterId::CorpseSlug) {
        *s = s.with(STARTER_MOVE_IDX, num % 3);
        num += 1;
    }
}
