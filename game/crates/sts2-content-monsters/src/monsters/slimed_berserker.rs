// PORT-STATUS: done
//! `SlimedBerserker` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SlimedBerserker.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, HasDeathSfx, CastSfx, GenerateMoveStateMachine, GenerateAnimator, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SlimedBerserker : MonsterModel
// {
//     private const string _smotherMove = "SMOTHER_MOVE";
//     private const int _pummelingRepeat = 4;
//     private const int _leechingDrain = 3;
//     private const int _vomitSlimeInDiscard = 10;
//     private const string _hugTrigger = "Hug";
//     private const string _vomitTrigger = "Vomit";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 281, 261);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public override bool HasDeathSfx => true;
//     protected override string CastSfx => "event:/sfx/enemy/enemy_attacks/slimed_berserker/slimed_berserker_buff";
//     private string SlimeSfx => "event:/sfx/enemy/enemy_attacks/slimed_berserker/slimed_berserker_slime";
//     private int PummelingDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     private int SmotherDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 33, 30);
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("VOMIT_ICHOR_MOVE", VomitIchorMove, new StatusIntent(10));
//         MoveState moveState2 = new MoveState("LEECHING_HUG_MOVE", LeechingHugMove, new DebuffIntent(), new BuffIntent());
//         MoveState moveState3 = new MoveState("SMOTHER_MOVE", SmotherMove, new SingleAttackIntent(SmotherDamage));
//         MoveState moveState4 = (MoveState)(moveState.FollowUpState = new MoveState("FURIOUS_PUMMELING_MOVE", FuriousPummelingMove, new MultiAttackIntent(PummelingDamage, 4)));
//         moveState4.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState3);
//         list.Add(moveState2);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task VomitIchorMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(SlimeSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Vomit", 0.7f);
//         await CardPileCmd.AddToCombatAndPreview<Slimed>(targets, PileType.Discard, 10, null);
//     }
//     private async Task LeechingHugMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(CastSfx);
//         await CreatureCmd.TriggerAnim(Creature, "Hug", 0.65f);
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 3m, null, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     private async Task FuriousPummelingMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(PummelingDamage).WithHitCount(4).OnlyPlayAnimOnce()
//             .FromMonster(this)
//             .WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, AttackSfx)
//             .Execute(null);
//     }
//     private async Task SmotherMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SmotherDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, AttackSfx)
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("hug");
//         AnimState animState3 = new AnimState("vomit");
//         AnimState animState4 = new AnimState("attack");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Hug", animState2);
//         creatureAnimator.AddAnyState("Vomit", animState3);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5);
//         return creatureAnimator;
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "SMOTHER_MOVE";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_misc::add_to_combat_and_preview_targets;

use sts2_core::monster::{attack, multi_attack};

pub struct SlimedBerserker;

const PUMMELING_REPEAT: i32 = 4;
const LEECHING_DRAIN: i32 = 3;
const VOMIT_SLIME_IN_DISCARD: i32 = 10;
const PUMMELING_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);
const SMOTHER_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 33, 30);

impl Hooks<CreatureId> for SlimedBerserker {}

impl MonsterBehavior for SlimedBerserker {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let vomit_ichor = b.mv("VOMIT_ICHOR_MOVE", vomit_ichor_move, vec![Intent::Status(VOMIT_SLIME_IN_DISCARD.into())]);
            let leeching_hug = b.mv("LEECHING_HUG_MOVE", leeching_hug_move, vec![Intent::Debuff, Intent::Buff]);
            let smother = b.mv("SMOTHER_MOVE", smother_move, vec![Intent::SingleAttack(SMOTHER_DAMAGE.into())]);
            let pummeling = b.mv("FURIOUS_PUMMELING_MOVE", furious_pummeling_move, vec![Intent::MultiAttack(PUMMELING_DAMAGE.into(), PUMMELING_REPEAT.into())]);
            b.follow(vomit_ichor, pummeling);
            b.follow(pummeling, leeching_hug);
            b.follow(leeching_hug, smother);
            b.follow(smother, vomit_ichor);
            b.initial(vomit_ichor);
        })
    }
}

fn vomit_ichor_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    // MP: `AddToCombatAndPreview<..>(targets, ...)`: every targeted player gets the cards.
    add_to_combat_and_preview_targets(cx, targets, CardId::Slimed, PileType::Discard, VOMIT_SLIME_IN_DISCARD)?;
    Ok(())
}

fn leeching_hug_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    // The Weak is applied with a null applier.
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, Dec::from_i32(LEECHING_DRAIN), None, None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(LEECHING_DRAIN), Some(me), None)?;
    Ok(())
}

fn furious_pummeling_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(PUMMELING_DAMAGE), PUMMELING_REPEAT)
}

fn smother_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SMOTHER_DAMAGE))
}
