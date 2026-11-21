// PORT-STATUS: done
//! `GremlinMerc` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/GremlinMerc.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, HasDeathSfx, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class GremlinMerc : MonsterModel
// {
//     private const string _attackBuffSfx = "event:/sfx/enemy/enemy_attacks/gremlin_merc/gremlin_merc_attack_buff";
//     private bool _hasSpoken;
//     private const string _attackDoubleTrigger = "AttackDouble";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 51, 47);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 53, 49);
//     public override bool HasDeathSfx => false;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Fur;
//     private int GimmeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 8, 7);
//     private int GimmeRepeat => 2;
//     private int DoubleSmashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 7, 6);
//     private int DoubleSmashRepeat => 2;
//     private int HeheDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 9, 8);
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SurprisePower>(new ThrowingPlayerChoiceContext(), Creature, 1m, Creature, null);
//         foreach (Player player in Creature.CombatState.Players)
//         {
//             ThieveryPower thieveryPower = (ThieveryPower)ModelDb.Power<ThieveryPower>().ToMutable();
//             thieveryPower.Target = player.Creature;
//             await PowerCmd.Apply(new ThrowingPlayerChoiceContext(), thieveryPower, Creature, 20m, Creature, null);
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("GIMME_MOVE", GimmeMove, new MultiAttackIntent(GimmeDamage, GimmeRepeat));
//         MoveState moveState2 = new MoveState("DOUBLE_SMASH_MOVE", DoubleSmashMove, new MultiAttackIntent(DoubleSmashDamage, DoubleSmashRepeat), new DebuffIntent());
//         MoveState moveState3 = new MoveState("HEHE_MOVE", HeheMove, new SingleAttackIntent(HeheDamage), new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task GimmeMove(IReadOnlyList<Creature> targets)
//     {
//         if (!_hasSpoken)
//         {
//             _hasSpoken = true;
//             LocString line = MonsterModel.L10NMonsterLookup("GREMLIN_MERC.moves.GIMME.banter");
//             TalkCmd.Play(line, Creature, VfxColor.Purple, VfxDuration.VeryShort);
//             await Cmd.CustomScaledWait(0.25f, 0.5f);
//         }
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_coin_explosion_regular");
//         await DamageCmd.Attack(GimmeDamage).WithHitCount(GimmeRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         foreach (ThieveryPower powerInstance in Creature.GetPowerInstances<ThieveryPower>())
//         {
//             await powerInstance.Steal();
//         }
//     }
//     private async Task DoubleSmashMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play(AttackSfx);
//         VfxCmd.PlayOnCreatureCenters(targets, "vfx/vfx_coin_explosion_regular");
//         await DamageCmd.Attack(DoubleSmashDamage).WithHitCount(DoubleSmashRepeat).FromMonster(this)
//             .WithAttackerAnim("AttackDouble", 0.15f)
//             .OnlyPlayAnimOnce()
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         foreach (ThieveryPower powerInstance in Creature.GetPowerInstances<ThieveryPower>())
//         {
//             await powerInstance.Steal();
//         }
//         await PowerCmd.Apply<WeakPower>(new ThrowingPlayerChoiceContext(), targets, 2m, Creature, null);
//     }
//     private async Task HeheMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(HeheDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/gremlin_merc/gremlin_merc_attack_buff")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         foreach (ThieveryPower powerInstance in Creature.GetPowerInstances<ThieveryPower>())
//         {
//             await powerInstance.Steal();
//         }
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack_single");
//         AnimState animState3 = new AnimState("attack_double");
//         AnimState animState4 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         creatureAnimator.AddAnyState("AttackDouble", animState3);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState4);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GremlinMerc;

const GIMME_DAMAGE: AscValue = AscValue::new(Ascension::ToughEnemies, 8, 7);
const GIMME_REPEAT: i32 = 2;
const DOUBLE_SMASH_DAMAGE: AscValue = AscValue::new(Ascension::ToughEnemies, 7, 6);
const DOUBLE_SMASH_REPEAT: i32 = 2;
const HEHE_DAMAGE: AscValue = AscValue::new(Ascension::ToughEnemies, 9, 8);

/// `ThieveryPower.DynamicVars.Gold.BaseValue` as a delta over the canonical 0 (`ThieveryPower`'s data slot).
const THIEVERY_GOLD: usize = 0;

// DROPPED: _hasSpoken: only gates the one-time banter line.

impl Hooks<CreatureId> for GremlinMerc {}

impl MonsterBehavior for GremlinMerc {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let gimme = b.mv("GIMME_MOVE", gimme_move, vec![Intent::MultiAttack(GIMME_DAMAGE.into(), GIMME_REPEAT.into())]);
            let double_smash =
                b.mv("DOUBLE_SMASH_MOVE", double_smash_move, vec![Intent::MultiAttack(DOUBLE_SMASH_DAMAGE.into(), DOUBLE_SMASH_REPEAT.into()), Intent::Debuff]);
            let hehe = b.mv("HEHE_MOVE", hehe_move, vec![Intent::SingleAttack(HEHE_DAMAGE.into()), Intent::Buff]);
            b.follow(gimme, double_smash);
            b.follow(double_smash, hehe);
            b.follow(hehe, gimme);
            b.initial(gimme);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SurprisePower, me, dec!(1), Some(me), None)?;
        // MP: `foreach (Player player in Creature.CombatState.Players)`: one ThieveryPower per player.
        for player in cx.player_creatures() {
            let thievery = PowerCmd::new_instance(cx.g, PowerId::ThieveryPower, me);
            cx.power_mut(thievery).target = Some(player);
            PowerCmd::apply_instance(cx, thievery, me, dec!(20), Some(me), None)?;
        }
        Ok(())
    }
}

/// `ThieveryPower.Steal()` (a public method of the power, called only from here).
fn steal(cx: &mut Cx, power: PowerRef) -> R {
    let Some(target) = cx.power(power).target else { return Ok(()) };
    // MP: `Target.Player` is the robbed player.
    let p = cx.player_of(target).expect("ThieveryPower.Target is a player");
    if !cx.is_dead(target) && cx.g.player(p).gold > 0 {
        let amount = cx.power(power).amount.min(cx.g.player(p).gold);
        // GoldLossType.Stolen only changes which run-history counter is bumped.
        PlayerCmd::lose_gold(cx, p, Dec::from_i32(amount))?;
        cx.power_mut(power).data[THIEVERY_GOLD] += amount;
    }
    Ok(())
}

fn steal_all(cx: &mut Cx, me: CreatureId) -> R {
    for power in cx.get_power_instances(me, PowerId::ThieveryPower) {
        steal(cx, power)?;
    }
    Ok(())
}

fn gimme_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(GIMME_DAMAGE))).with_hit_count(GIMME_REPEAT).from_monster(me).execute(cx)?;
    steal_all(cx, me)?;
    Ok(())
}

fn double_smash_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(DOUBLE_SMASH_DAMAGE))).with_hit_count(DOUBLE_SMASH_REPEAT).from_monster(me).execute(cx)?;
    steal_all(cx, me)?;
    PowerCmd::apply_all(cx, PowerId::WeakPower, targets, dec!(2), Some(me), None)?;
    Ok(())
}

fn hehe_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(HEHE_DAMAGE))).from_monster(me).execute(cx)?;
    steal_all(cx, me)?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, dec!(2), Some(me), None)?;
    Ok(())
}
