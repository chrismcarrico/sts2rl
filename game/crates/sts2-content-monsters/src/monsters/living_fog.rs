// PORT-STATUS: done
//! `LivingFog` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LivingFog.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, ShouldFadeAfterDeath, DeathSfx, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LivingFog : MonsterModel
// {
//     private int _bloatAmount = 1;
//     private const string _spawnBombTrigger = "SpawnBomb";
//     private const string _attackBlowSfx = "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_attack_blow";
//     private const string _summonSfx = "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_summon";
//     private const string _appearsSfx = "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_minion_appear";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 82, 80);
//     public override int MaxInitialHp => MinInitialHp;
//     private int AdvancedGasDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int BloatDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 6, 5);
//     private int SuperGasBlastDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     private int BloatAmount
//     {
//         get
//         {
//             return _bloatAmount;
//         }
//         set
//         {
//             AssertMutable();
//             _bloatAmount = value;
//         }
//     }
//     public override bool ShouldFadeAfterDeath => false;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_die";
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("ADVANCED_GAS_MOVE", AdvancedGasMove, new SingleAttackIntent(AdvancedGasDamage), new CardDebuffIntent());
//         MoveState moveState2 = new MoveState("BLOAT_MOVE", BloatMove, new SingleAttackIntent(BloatDamage), new SummonIntent());
//         MoveState moveState3 = new MoveState("SUPER_GAS_BLAST_MOVE", SuperGasBlastMove, new SingleAttackIntent(SuperGasBlastDamage));
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState3);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task AdvancedGasMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(AdvancedGasDamage).FromMonster(this).WithAttackerAnim("Cast", 1.25f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_attack_blow")
//             .WithHitVfxNode((Creature _) => NGaseousImpactVfx.Create(CombatSide.Player, CombatState, new Color("#402f45")))
//             .Execute(null);
//         await PowerCmd.Apply<SmoggyPower>(new ThrowingPlayerChoiceContext(), targets, 1m, Creature, null);
//     }
//     private async Task BloatMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/living_fog/living_fog_summon");
//         await CreatureCmd.TriggerAnim(Creature, "SpawnBomb", 0.35f);
//         for (int i = 0; i < BloatAmount; i++)
//         {
//             string text = CombatState.Encounter?.GetNextSlot(CombatState);
//             if (!string.IsNullOrEmpty(text))
//             {
//                 SfxCmd.Play("event:/sfx/enemy/enemy_attacks/living_fog/living_fog_minion_appear");
//                 await CreatureCmd.Add<GasBomb>(CombatState, text);
//             }
//         }
//         await DamageCmd.Attack(BloatDamage).FromMonster(this).WithAttackerAnim("Attack", 0.1f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_attack_blow")
//             .WithHitVfxNode((Creature _) => NGaseousImpactVfx.Create(CombatSide.Player, CombatState, new Color("#402f45")))
//             .Execute(null);
//     }
//     private async Task SuperGasBlastMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SuperGasBlastDamage).FromMonster(this).WithAttackerAnim("Attack", 0.1f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/living_fog/living_fog_attack_blow")
//             .WithHitVfxNode((Creature _) => NGaseousImpactVfx.Create(CombatSide.Player, CombatState, new Color("#402f45")))
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("debuff");
//         AnimState animState3 = new AnimState("spawn_bomb");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState3.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("SpawnBomb", animState3);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LivingFog;

/// `_bloatAmount`: initialised to 1 and never changed (its setter has no caller).
const BLOAT_AMOUNT: i32 = 1;

const ADVANCED_GAS_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const BLOAT_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 6, 5);
const SUPER_GAS_BLAST_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);

impl Hooks<CreatureId> for LivingFog {}

impl MonsterBehavior for LivingFog {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let advanced_gas = b.mv("ADVANCED_GAS_MOVE", advanced_gas_move, vec![Intent::SingleAttack(ADVANCED_GAS_DAMAGE.into()), Intent::CardDebuff]);
            let bloat = b.mv("BLOAT_MOVE", bloat_move, vec![Intent::SingleAttack(BLOAT_DAMAGE.into()), Intent::Summon]);
            let super_gas_blast = b.mv("SUPER_GAS_BLAST_MOVE", super_gas_blast_move, vec![Intent::SingleAttack(SUPER_GAS_BLAST_DAMAGE.into())]);
            b.follow(advanced_gas, bloat);
            b.follow(bloat, super_gas_blast);
            b.follow(super_gas_blast, bloat);
            b.initial(advanced_gas);
        })
    }
}

fn advanced_gas_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(ADVANCED_GAS_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::SmoggyPower, targets, dec!(1), Some(me), None)?;
    Ok(())
}

fn bloat_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    for _ in 0..BLOAT_AMOUNT {
        // `CombatState.Encounter?.GetNextSlot(CombatState)`: empty without an encounter or a free slot.
        let text = combat::next_free_slot(cx.g);
        if !text.is_empty() {
            CreatureCmd::add(cx, MonsterId::GasBomb, Some(text))?;
        }
    }
    DamageCmd::attack(Dec::from_i32(cx.asc(BLOAT_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn super_gas_blast_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(SUPER_GAS_BLAST_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}
