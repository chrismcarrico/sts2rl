// PORT-STATUS: done
//! `TheForgotten` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheForgotten.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheForgotten : MonsterModel
// {
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 111, 106);
//     public override int MaxInitialHp => MinInitialHp;
//     private int DreadDamage
//     {
//         get
//         {
//             int valueIfAscension = AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 13);
//             return valueIfAscension + Creature.GetPowerAmount<DexterityPower>();
//         }
//     }
//     private int DebilitatingSmogDexStealAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 2, 2);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     public override async Task AfterAddedToRoom()
//     {
//         await PowerCmd.Apply<PossessSpeedPower>(new ThrowingPlayerChoiceContext(), Creature, 1m, null, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("MIASMA", MiasmaMove, new DebuffIntent(), new DefendIntent(), new BuffIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("DREAD", DreadMove, new SingleAttackIntent(() => DreadDamage)));
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task MiasmaMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 0.5f);
//         await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), targets, -DebilitatingSmogDexStealAmount, Creature, null);
//         await CreatureCmd.GainBlock(Creature, 8m, ValueProp.Move, null);
//         await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Creature, DebilitatingSmogDexStealAmount, Creature, null);
//     }
//     private async Task DreadMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(DreadDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheForgotten;

const DREAD_BASE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 13);
const DEBILITATING_SMOG_DEX_STEAL_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 2, 2);

impl Hooks<CreatureId> for TheForgotten {}

/// `DreadDamage`: the base value plus the monster's own Dexterity.
fn dread_damage(g: &Game, me: CreatureId) -> i32 {
    g.asc(DREAD_BASE_DAMAGE) + g.power_amount(me, PowerId::DexterityPower)
}

impl MonsterBehavior for TheForgotten {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let miasma = b.mv("MIASMA", miasma_move, vec![Intent::Debuff, Intent::Defend, Intent::Buff]);
            let dread = b.mv("DREAD", dread_move, vec![Intent::SingleAttack(Amt::Dyn(dread_damage))]);
            b.follow(miasma, dread);
            b.follow(dread, miasma);
            b.initial(miasma);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::PossessSpeedPower, me, Dec::ONE, None, None)?;
        Ok(())
    }
}

fn miasma_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    let amount = cx.asc(DEBILITATING_SMOG_DEX_STEAL_AMOUNT);
    PowerCmd::apply_all(cx, PowerId::DexterityPower, targets, Dec::from_i32(-amount), Some(me), None)?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(8), ValueProp::MOVE, None)?;
    PowerCmd::apply(cx, PowerId::DexterityPower, me, Dec::from_i32(amount), Some(me), None)?;
    Ok(())
}

fn dread_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    let damage = dread_damage(cx.g, me);
    DamageCmd::attack(Dec::from_i32(damage)).from_monster(me).execute(cx)?;
    Ok(())
}
