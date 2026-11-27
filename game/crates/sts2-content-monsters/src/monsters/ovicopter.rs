// PORT-STATUS: done
//! `Ovicopter` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Ovicopter.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, AttackSfx, TakeDamageSfxType, AfterAddedToRoom, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Ovicopter : MonsterModel
// {
//     private const string _tenderizerMove = "TENDERIZER_MOVE";
//     private const string _layTrigger = "layTrigger";
//     private const string _buffTrigger = "buffTrigger";
//     private const string _idleLoop = "event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_idle_loop";
//     private const string _laySfx = "event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_lay";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 126, 124);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 132, 130);
//     private int SmashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 16);
//     private int TenderizerDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int NutritionalPasteStrengthAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_die";
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_attack";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     private bool CanLay => Creature.CombatState.GetTeammatesOf(Creature).Count((Creature c) => c.IsAlive) <= 3;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         SfxCmd.PlayLoop("event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_idle_loop");
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         SfxCmd.StopLoop("event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_idle_loop");
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("LAY_EGGS_MOVE", LayEggsMove, new SummonIntent());
//         MoveState moveState2 = new MoveState("SMASH_MOVE", SmashMove, new SingleAttackIntent(SmashDamage));
//         MoveState moveState3 = new MoveState("TENDERIZER_MOVE", TenderizerMove, new SingleAttackIntent(TenderizerDamage), new DebuffIntent());
//         MoveState moveState4 = new MoveState("NUTRITIONAL_PASTE_MOVE", NutritionalPasteMove, new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("SUMMON_BRANCH_STATE");
//         moveState.FollowUpState = moveState2;
//         moveState4.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = conditionalBranchState;
//         conditionalBranchState.AddState(moveState, () => CanLay);
//         conditionalBranchState.AddState(moveState4, () => !CanLay);
//         list.Add(moveState4);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(conditionalBranchState);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task LayEggsMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_lay");
//         await CreatureCmd.TriggerAnim(Creature, "layTrigger", 1f);
//         for (int i = 0; i < 3; i++)
//         {
//             string text = CombatState.Encounter?.Slots.LastOrDefault((string s) => CombatState.Enemies.All((Creature c) => c.SlotName != s));
//             if (text != null)
//             {
//                 Creature target = await CreatureCmd.Add<ToughEgg>(CombatState, text);
//                 await PowerCmd.Apply<MinionPower>(new ThrowingPlayerChoiceContext(), target, 1m, Creature, null);
//             }
//         }
//     }
//     private async Task NutritionalPasteMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/egg_layer/egg_layer_lay");
//         await CreatureCmd.TriggerAnim(Creature, "buffTrigger", 1f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, NutritionalPasteStrengthAmount, Creature, null);
//     }
//     private async Task SmashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SmashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task TenderizerMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(TenderizerDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("buff");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState6 = new AnimState("lay");
//         animState3.NextState = animState;
//         animState2.NextState = animState;
//         animState4.NextState = animState;
//         animState6.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("layTrigger", animState6);
//         creatureAnimator.AddAnyState("buffTrigger", animState3);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "TENDERIZER_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct Ovicopter;

const SMASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 16);
const TENDERIZER_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const NUTRITIONAL_PASTE_STRENGTH_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);

impl Hooks<CreatureId> for Ovicopter {}

/// `CanLay`
fn can_lay(g: &Game, me: CreatureId) -> bool {
    // MP-OK: `GetTeammatesOf(Creature)` is the enemy side (the monster's teammates), not players.
    g.teammates_of(me).iter().filter(|&&c| g.is_alive(c)).count() <= 3
}
fn cannot_lay(g: &Game, me: CreatureId) -> bool {
    !can_lay(g, me)
}

impl MonsterBehavior for Ovicopter {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let lay = b.mv("LAY_EGGS_MOVE", lay_eggs_move, vec![Intent::Summon]);
            let smash = b.mv("SMASH_MOVE", smash_move, vec![Intent::SingleAttack(SMASH_DAMAGE.into())]);
            let tenderizer = b.mv("TENDERIZER_MOVE", tenderizer_move, vec![Intent::SingleAttack(TENDERIZER_DAMAGE.into()), Intent::Debuff]);
            let paste = b.mv("NUTRITIONAL_PASTE_MOVE", nutritional_paste_move, vec![Intent::Buff]);
            let branch = b.conditional("SUMMON_BRANCH_STATE");
            b.follow(lay, smash);
            b.follow(paste, smash);
            b.follow(smash, tenderizer);
            b.follow(tenderizer, branch);
            b.cond(branch, lay, can_lay);
            b.cond(branch, paste, cannot_lay);
            b.initial(lay);
        })
    }
    // DROPPED: AfterAddedToRoom / BeforeRemovedFromRoom: idle SFX loop.
}

fn lay_eggs_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    for _ in 0..3 {
        // `CombatState.Encounter?.Slots.LastOrDefault(s => CombatState.Enemies.All(c => c.SlotName != s))`
        let text: Option<&'static str> = cx.combat().encounter.and_then(|e| {
            let slots = e.def().slots;
            let enemies = cx.enemies();
            (0..slots.len()).rev().find(|&i| enemies.iter().all(|&c| cx.creature(c).slot != i as i8)).map(|i| slots[i])
        });
        if let Some(text) = text {
            let target = CreatureCmd::add(cx, MonsterId::ToughEgg, Some(text))?;
            PowerCmd::apply(cx, PowerId::MinionPower, target, Dec::ONE, Some(me), None)?;
        }
    }
    Ok(())
}

fn nutritional_paste_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(NUTRITIONAL_PASTE_STRENGTH_AMOUNT)), Some(me), None)?;
    Ok(())
}

fn smash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SMASH_DAMAGE), 1)
}

fn tenderizer_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(TENDERIZER_DAMAGE), 1)?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, dec!(2), Some(me), None)?;
    Ok(())
}
