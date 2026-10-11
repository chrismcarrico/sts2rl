// PORT-STATUS: done
//! `GasBomb` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/GasBomb.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, ShouldFadeAfterDeath, DeathSfx, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class GasBomb : MonsterModel
// {
//     private const string _explodeTrigger = "ExplodeTrigger";
//     private bool _hasExploded;
//     private const string _explodeSfx = "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_explode";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 8, 7);
//     public override int MaxInitialHp => MinInitialHp;
//     private int ExplodeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     private bool HasExploded
//     {
//         get
//         {
//             return _hasExploded;
//         }
//         set
//         {
//             AssertMutable();
//             _hasExploded = value;
//         }
//     }
//     public override bool ShouldFadeAfterDeath => false;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_minion_die";
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<MinionPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("EXPLODE_MOVE", ExplodeMove, new DeathBlowIntent(() => ExplodeDamage));
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task ExplodeMove(IReadOnlyList<Creature> targets)
//     {
//         HasExploded = true;
//         await DamageCmd.Attack(ExplodeDamage).FromMonster(this).WithAttackerAnim("ExplodeTrigger", 0.1f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_explode")
//             .WithHitVfxNode((Creature _) => NGaseousImpactVfx.Create(CombatSide.Player, CombatState, new Color("#402f45")))
//             .Execute(null);
//         await CreatureCmd.Kill(Creature);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("spawn");
//         AnimState state = new AnimState("explode");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state2 = new AnimState("die");
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState2.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState2, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state2, () => !HasExploded);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         creatureAnimator.AddAnyState("ExplodeTrigger", state);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GasBomb;

/// `_hasExploded` (only the animator reads it).
const HAS_EXPLODED: usize = 0;

const EXPLODE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);

impl Hooks<CreatureId> for GasBomb {}

impl MonsterBehavior for GasBomb {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            // No follow-up state in the C# either: the bomb kills itself when it performs the move.
            let explode = b.mv("EXPLODE_MOVE", explode_move, vec![Intent::DeathBlow(EXPLODE_DAMAGE.into())]);
            b.initial(explode);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::MinionPower, me, dec!(1), Some(me), None)?;
        Ok(())
    }
}

fn explode_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[HAS_EXPLODED] = 1;
    DamageCmd::attack(Dec::from_i32(cx.asc(EXPLODE_DAMAGE))).from_monster(me).execute(cx)?;
    CreatureCmd::kill(cx, me, false)?;
    Ok(())
}
