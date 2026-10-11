// PORT-STATUS: done
//! `GlobeHead` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/GlobeHead.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, ShouldShowMoveInBestiary
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class GlobeHead : MonsterModel
// {
//     private const string _galvanicBurstMove = "GALVANIC_BURST";
//     private const string _chargeSfx = "event:/sfx/enemy/enemy_attacks/globe_head/globe_head_charge";
//     private const string _slapSfx = "event:/sfx/enemy/enemy_attacks/globe_head/globe_head_slap";
//     private const int _thunderStrikeRepeat = 3;
//     private const int _shockingSlapFrail = 2;
//     private const int _galvanicBurstStr = 2;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 158, 148);
//     public override int MaxInitialHp => MinInitialHp;
//     private int ThunderStrikeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 6);
//     private int ShockingSlapDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 14, 13);
//     private int GalvanicBurstDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 16);
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Armor;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<GalvanicPower>(new ThrowingPlayerChoiceContext(), Creature, 6m, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("THUNDER_STRIKE", ThunderStrike, new MultiAttackIntent(ThunderStrikeDamage, 3));
//         MoveState moveState2 = new MoveState("SHOCKING_SLAP", ShockingSlap, new SingleAttackIntent(ShockingSlapDamage), new DebuffIntent());
//         MoveState moveState3 = new MoveState("GALVANIC_BURST", GalvanicBurstMove, new SingleAttackIntent(GalvanicBurstDamage), new BuffIntent());
//         moveState2.FollowUpState = moveState;
//         moveState.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState2;
//         list.Add(moveState2);
//         list.Add(moveState);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState2);
//     }
//     private async Task ThunderStrike(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ThunderStrikeDamage).WithHitCount(3).FromMonster(this)
//             .WithAttackerAnim("Cast", 0.5f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/globe_head/globe_head_charge")
//             .WithHitFx("vfx/vfx_attack_lightning")
//             .Execute(null);
//     }
//     private async Task ShockingSlap(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ShockingSlapDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/globe_head/globe_head_slap")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await PowerCmd.Apply<FrailPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task GalvanicBurstMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(GalvanicBurstDamage).FromMonster(this).WithAttackerAnim("Attack", 0.5f)
//             .WithHitFx("vfx/vfx_attack_lightning", null, "blunt_attack.mp3")
//             .Execute(null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     protected override bool ShouldShowMoveInBestiary(string moveStateId)
//     {
//         return moveStateId != "GALVANIC_BURST";
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::{attack, multi_attack};

pub struct GlobeHead;

const THUNDER_STRIKE_REPEAT: i32 = 3;
const SHOCKING_SLAP_FRAIL: i32 = 2;
const GALVANIC_BURST_STR: i32 = 2;
const THUNDER_STRIKE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 6);
const SHOCKING_SLAP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 14, 13);
const GALVANIC_BURST_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 16);

impl Hooks<CreatureId> for GlobeHead {}

impl MonsterBehavior for GlobeHead {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let thunder_strike = b.mv("THUNDER_STRIKE", thunder_strike, vec![Intent::MultiAttack(THUNDER_STRIKE_DAMAGE.into(), THUNDER_STRIKE_REPEAT.into())]);
            let shocking_slap = b.mv("SHOCKING_SLAP", shocking_slap, vec![Intent::SingleAttack(SHOCKING_SLAP_DAMAGE.into()), Intent::Debuff]);
            let galvanic_burst = b.mv("GALVANIC_BURST", galvanic_burst_move, vec![Intent::SingleAttack(GALVANIC_BURST_DAMAGE.into()), Intent::Buff]);
            b.follow(shocking_slap, thunder_strike);
            b.follow(thunder_strike, galvanic_burst);
            b.follow(galvanic_burst, shocking_slap);
            b.initial(shocking_slap);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::GalvanicPower, me, Dec::from_i32(6), Some(me), None)?;
        Ok(())
    }
}

fn thunder_strike(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(THUNDER_STRIKE_DAMAGE), THUNDER_STRIKE_REPEAT)
}

fn shocking_slap(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(SHOCKING_SLAP_DAMAGE))?;
    PowerCmd::apply_all(cx, PowerId::FrailPower, targets, Dec::from_i32(SHOCKING_SLAP_FRAIL), Some(me), None)?;
    Ok(())
}

fn galvanic_burst_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(GALVANIC_BURST_DAMAGE))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(GALVANIC_BURST_STR), Some(me), None)?;
    Ok(())
}
