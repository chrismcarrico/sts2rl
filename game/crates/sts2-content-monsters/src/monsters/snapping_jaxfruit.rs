// PORT-STATUS: done
//! `SnappingJaxfruit` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SnappingJaxfruit.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SnappingJaxfruit : MonsterModel
// {
//     private const string _idleLoopSfx = "event:/sfx/enemy/enemy_attacks/orb_plant/orb_plant_idle_loop";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 34, 31);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 36, 33);
//     private int EnergyDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Plant;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         SfxCmd.PlayLoop(Creature, "event:/sfx/enemy/enemy_attacks/orb_plant/orb_plant_idle_loop");
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         SfxCmd.StopLoop(Creature, "event:/sfx/enemy/enemy_attacks/orb_plant/orb_plant_idle_loop");
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ENERGY_ORB_MOVE", EnergyOrb, new SingleAttackIntent(EnergyDamage), new BuffIntent());
//         moveState.FollowUpState = moveState;
//         list.Add(moveState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     public async Task EnergyOrb(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = Creature.GetCreatureNode();
//             if (creatureNode != null)
//             {
//                 Creature target = LocalContext.GetMe(CombatState)?.Creature;
//                 creatureNode.GetSpecialNode<NSnappingJaxfruitVfx>("Visuals/NSnappingJaxfruitVfx")?.SetTarget(target);
//             }
//         }
//         await DamageCmd.Attack(EnergyDamage).FromMonster(this).WithAttackerAnim("Cast", 0.25f)
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState3 = new AnimState("cast");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Hit", animState2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::attack;

pub struct SnappingJaxfruit;

const ENERGY_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);

// DROPPED: AfterAddedToRoom / BeforeRemovedFromRoom: only start and stop a looping SFX.
impl Hooks<CreatureId> for SnappingJaxfruit {}

impl MonsterBehavior for SnappingJaxfruit {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let energy_orb = b.mv("ENERGY_ORB_MOVE", energy_orb_move, vec![Intent::SingleAttack(ENERGY_DAMAGE.into()), Intent::Buff]);
            b.follow(energy_orb, energy_orb);
            b.initial(energy_orb);
        })
    }
}

/// `EnergyOrb`
// MP-OK: `LocalContext.GetMe(CombatState)` only aims the VFX node at the local player.
fn energy_orb_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(ENERGY_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(2), Some(me), None)?;
    Ok(())
}
