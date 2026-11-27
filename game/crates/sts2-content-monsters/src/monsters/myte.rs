// PORT-STATUS: done
//! `Myte` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Myte.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Myte : MonsterModel
// {
//     private const int _toxicCount = 2;
//     private const string _suckTrigger = "Suck";
//     private const string _attackSfx = "event:/sfx/enemy/enemy_attacks/mite/mite_attack";
//     private const string _castSfx = "event:/sfx/enemy/enemy_attacks/mite/mite_cast";
//     private const string _suckSfx = "event:/sfx/enemy/enemy_attacks/mite/mite_suck";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 64, 61);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 69, 67);
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 13);
//     private int SuckDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 4);
//     private int SuckStrength => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/mite/mite_die";
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("TOXIC_MOVE", ToxicMove, new StatusIntent(2));
//         MoveState moveState2 = new MoveState("BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState3 = new MoveState("SUCK_MOVE", SuckMove, new SingleAttackIntent(SuckDamage), new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         conditionalBranchState.AddState(moveState, () => Creature.SlotName == "first");
//         conditionalBranchState.AddState(moveState3, () => Creature.SlotName == "second");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task ToxicMove(IReadOnlyList<Creature> targets)
//     {
//         if (TestMode.IsOff)
//         {
//             NCreature creatureNode = Creature.GetCreatureNode();
//             if (creatureNode != null)
//             {
//                 Creature target = LocalContext.GetMe(CombatState)?.Creature;
//                 creatureNode.GetSpecialNode<NMyteVfx>("%NMyteVfx")?.SetTarget(target);
//             }
//         }
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/mite/mite_cast");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.6f);
//         await CardPileCmd.AddToCombatAndPreview<Toxic>(targets, PileType.Hand, 2, null);
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/mite/mite_attack")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task SuckMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SuckDamage).FromMonster(this).WithAttackerAnim("Suck", 0.4f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/mite/mite_suck")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, SuckStrength, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState5 = new AnimState("suck");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Suck", animState5);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::multi_attack;

pub struct Myte;

const TOXIC_COUNT: i32 = 2;
const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 13);
const SUCK_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 4);
const SUCK_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

impl Hooks<CreatureId> for Myte {}

fn in_first(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("first")
}
fn in_second(g: &Game, me: CreatureId) -> bool {
    monster::slot_name(g, me) == Some("second")
}

impl MonsterBehavior for Myte {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let toxic = b.mv("TOXIC_MOVE", toxic_move, vec![Intent::Status(TOXIC_COUNT.into())]);
            let bite = b.mv("BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
            let suck = b.mv("SUCK_MOVE", suck_move, vec![Intent::SingleAttack(SUCK_DAMAGE.into()), Intent::Buff]);
            // The C# never adds INIT_MOVE to the state list; it is only the initial state.
            let init = b.conditional("INIT_MOVE");
            b.cond(init, toxic, in_first);
            b.cond(init, suck, in_second);
            b.follow(toxic, bite);
            b.follow(bite, suck);
            b.follow(suck, toxic);
            b.initial(init);
        })
    }
}

fn toxic_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP-OK: `LocalContext.GetMe(CombatState)` (in the TestMode.IsOff block) only aims the VFX at the local player.
    // The `TestMode.IsOff` block only aims a VFX node.
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Toxic, PileType::Hand, TOXIC_COUNT)?;
    Ok(())
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(BITE_DAMAGE), 1)
}

fn suck_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SUCK_DAMAGE), 1)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(SUCK_STRENGTH)), Some(me), None)?;
    Ok(())
}
