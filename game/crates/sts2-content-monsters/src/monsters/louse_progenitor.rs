// PORT-STATUS: done
//! `LouseProgenitor` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/LouseProgenitor.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, AttackSfx, DeathSfx, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class LouseProgenitor : MonsterModel
// {
//     public const string curlTrigger = "Curl";
//     private const string _uncurlTrigger = "Uncurl";
//     private const string _webTrigger = "Web";
//     private const string _webSfx = "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_attack_web";
//     public const string curlSfx = "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_curl";
//     private const string _uncurlSfx = "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_uncurl";
//     private bool _curled;
//     private const int _webFrail = 2;
//     private const int _growStrength = 5;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 138, 134);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 141, 136);
//     protected override string AttackSfx => "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_attack";
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_die";
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     public bool Curled
//     {
//         get
//         {
//             return _curled;
//         }
//         set
//         {
//             AssertMutable();
//             _curled = value;
//         }
//     }
//     private int WebDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 10, 9);
//     private int PounceDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 16, 14);
//     private int CurlBlock => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 18, 14);
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<CurlUpPower>(new ThrowingPlayerChoiceContext(), Creature, CurlBlock, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("WEB_CANNON_MOVE", WebMove, new SingleAttackIntent(WebDamage), new DebuffIntent());
//         MoveState moveState2 = new MoveState("POUNCE_MOVE", PounceMove, new SingleAttackIntent(PounceDamage));
//         MoveState moveState3 = (MoveState)(moveState.FollowUpState = new MoveState("CURL_AND_GROW_MOVE", CurlAndGrowMove, new DefendIntent(), new BuffIntent()));
//         moveState3.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState;
//         list.Add(moveState3);
//         list.Add(moveState);
//         list.Add(moveState2);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task WebMove(IReadOnlyList<Creature> targets)
//     {
//         if (Curled)
//         {
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_uncurl");
//             await CreatureCmd.TriggerAnim(Creature, "Uncurl", 0.9f);
//             Curled = false;
//         }
//         await DamageCmd.Attack(WebDamage).FromMonster(this).WithAttackerAnim("Web", 0.2f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_attack_web")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task CurlAndGrowMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_curl");
//         await CreatureCmd.TriggerAnim(Creature, "Curl", 0.25f);
//         await CreatureCmd.GainBlock(Creature, CurlBlock, ValueProp.Move, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 5m, Creature, null);
//         Curled = true;
//     }
//     private async Task PounceMove(IReadOnlyList<Creature> targets)
//     {
//         if (Curled)
//         {
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_uncurl");
//             await CreatureCmd.TriggerAnim(Creature, "Uncurl", 0.9f);
//             Curled = false;
//         }
//         await DamageCmd.Attack(PounceDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, AttackSfx)
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("curl");
//         AnimState animState3 = new AnimState("uncurl");
//         AnimState animState4 = new AnimState("curled_loop", isLooping: true);
//         AnimState animState5 = new AnimState("attack");
//         AnimState animState6 = new AnimState("attack_web");
//         AnimState animState7 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState state2 = new AnimState("die_curled");
//         animState.AddBranch("Curl", animState2);
//         animState.AddBranch("Attack", animState5);
//         animState.AddBranch("Web", animState6);
//         animState.AddBranch("Hit", animState7);
//         animState.AddBranch("Dead", state);
//         animState2.NextState = animState4;
//         animState4.AddBranch("Uncurl", animState3);
//         animState4.AddBranch("Dead", state2);
//         animState5.NextState = animState;
//         animState5.AddBranch("Hit", animState7);
//         animState5.AddBranch("Dead", state);
//         animState6.NextState = animState;
//         animState6.AddBranch("Hit", animState7);
//         animState6.AddBranch("Dead", state);
//         animState7.NextState = animState;
//         animState7.AddBranch("Hit", animState7);
//         animState7.AddBranch("Dead", state);
//         animState7.AddBranch("Curl", animState2);
//         animState3.NextState = animState;
//         return new CreatureAnimator(animState, controller);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct LouseProgenitor;

/// `_curled` (also set by `CurlUpPower`).
pub use sts2_core::shared::hive::LOUSE_PROGENITOR_CURLED as CURLED;

const WEB_FRAIL: i32 = 2;
const GROW_STRENGTH: i32 = 5;
const WEB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 10, 9);
const POUNCE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 16, 14);
const CURL_BLOCK: AscValue = AscValue::new(Ascension::ToughEnemies, 18, 14);

impl Hooks<CreatureId> for LouseProgenitor {}

impl MonsterBehavior for LouseProgenitor {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let web = b.mv("WEB_CANNON_MOVE", web_move, vec![Intent::SingleAttack(WEB_DAMAGE.into()), Intent::Debuff]);
            let pounce = b.mv("POUNCE_MOVE", pounce_move, vec![Intent::SingleAttack(POUNCE_DAMAGE.into())]);
            let curl = b.mv("CURL_AND_GROW_MOVE", curl_and_grow_move, vec![Intent::Defend, Intent::Buff]);
            b.follow(web, curl);
            b.follow(curl, pounce);
            b.follow(pounce, web);
            b.initial(web);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::CurlUpPower, me, Dec::from_i32(cx.asc(CURL_BLOCK)), Some(me), None)?;
        Ok(())
    }
}

fn web_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    if cx.monster(me).state[CURLED] != 0 {
        cx.monster_mut(me).state[CURLED] = 0;
    }
    multi_attack(cx, me, cx.asc(WEB_DAMAGE), 1)?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(WEB_FRAIL), Some(me), None)?;
    Ok(())
}

fn curl_and_grow_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    CreatureCmd::gain_block(cx, me, Dec::from_i32(cx.asc(CURL_BLOCK)), ValueProp::MOVE, None)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(GROW_STRENGTH), Some(me), None)?;
    cx.monster_mut(me).state[CURLED] = 1;
    Ok(())
}

fn pounce_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    if cx.monster(me).state[CURLED] != 0 {
        cx.monster_mut(me).state[CURLED] = 0;
    }
    multi_attack(cx, me, cx.asc(POUNCE_DAMAGE), 1)
}
