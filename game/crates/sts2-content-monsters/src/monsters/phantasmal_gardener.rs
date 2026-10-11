// PORT-STATUS: done
//! `PhantasmalGardener` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/PhantasmalGardener.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, ShouldFadeAfterDeath, TakeDamageSfxType, DeathSfx, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class PhantasmalGardener : MonsterModel
// {
//     private int _enlargeTriggers;
//     private const string _attackMultiTrigger = "AttackMulti";
//     public const string blockStartTrigger = "BlockStart";
//     public const string blockEndTrigger = "BlockEnd";
//     private const string _biteSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_attack_bite";
//     private const string _lickSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_attack_lick";
//     private const string _buffSfx = "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_buff";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 27, 26);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 32, 31);
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 5);
//     private int LashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 7, 7);
//     private int FlailDamage => 1;
//     private int FlailRepeat => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 3);
//     private int EnlargeStr => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private int SkittishAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 7, 6);
//     public int EnlargeTriggers
//     {
//         get
//         {
//             return _enlargeTriggers;
//         }
//         set
//         {
//             AssertMutable();
//             _enlargeTriggers = value;
//         }
//     }
//     public override bool ShouldFadeAfterDeath => false;
//     public float CurrentScale { get; private set; } = 1f;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public override string DeathSfx => "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_die";
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         MegaSkeletonDataResource data = skeleton.GetData();
//         string slotName = Creature.SlotName;
//         if ((slotName == "first" || slotName == "third") ? true : false)
//         {
//             megaSkin.AddSkin(data.FindSkin("tall"));
//         }
//         else
//         {
//             megaSkin.AddSkin(data.FindSkin("short"));
//         }
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         await PowerCmd.Apply<SkittishPower>(new ThrowingPlayerChoiceContext(), Creature, SkittishAmount, Creature, null);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState2 = new MoveState("LASH_MOVE", LashMove, new SingleAttackIntent(LashDamage));
//         MoveState moveState3 = new MoveState("FLAIL_MOVE", FlailMove, new MultiAttackIntent(FlailDamage, FlailRepeat));
//         MoveState moveState4 = new MoveState("ENLARGE_MOVE", EnlargeMove, new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("INIT_MOVE");
//         conditionalBranchState.AddState(moveState3, () => Creature.SlotName == "first");
//         conditionalBranchState.AddState(moveState, () => Creature.SlotName == "second");
//         conditionalBranchState.AddState(moveState2, () => Creature.SlotName == "third");
//         conditionalBranchState.AddState(moveState4, () => Creature.SlotName == "fourth");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState4);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, conditionalBranchState);
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Creature)?.SetDefaultScaleTo(CurrentScale, 0.75f);
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_attack_bite")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task LashMove(IReadOnlyList<Creature> targets)
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Creature)?.SetDefaultScaleTo(CurrentScale, 0.75f);
//         await DamageCmd.Attack(LashDamage).FromMonster(this).WithAttackerAnim("Attack", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_attack_bite")
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     private async Task FlailMove(IReadOnlyList<Creature> targets)
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Creature)?.SetDefaultScaleTo(CurrentScale, 0.35f);
//         await DamageCmd.Attack(FlailDamage).WithHitCount(FlailRepeat).OnlyPlayAnimOnce()
//             .FromMonster(this)
//             .WithAttackerAnim("AttackMulti", 0.3f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_attack_lick")
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task EnlargeMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/phantasmal_gardeners/phantasmal_gardeners_buff");
//         await CreatureCmd.TriggerAnim(Creature, "Cast", 1.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, EnlargeStr, Creature, null);
//         EnlargeTriggers++;
//         CurrentScale = 1f + 0.1f * Mathf.Log((float)EnlargeTriggers + 1f);
//         NCombatRoom.Instance?.GetCreatureNode(Creature)?.SetDefaultScaleTo(CurrentScale, 0.75f);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("buff");
//         AnimState animState3 = new AnimState("attack");
//         AnimState animState4 = new AnimState("attack_multi");
//         AnimState animState5 = new AnimState("hurt_extended");
//         AnimState animState6 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState nextState = new AnimState("block_loop", isLooping: true);
//         AnimState animState7 = new AnimState("block_start");
//         AnimState animState8 = new AnimState("block_end");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = nextState;
//         animState7.NextState = nextState;
//         animState8.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Idle", animState);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("AttackMulti", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("Hit", animState5, () => !Creature.GetPower<SkittishPower>().HasGainedBlockThisTurn);
//         creatureAnimator.AddAnyState("Hit", animState6, () => Creature.GetPower<SkittishPower>().HasGainedBlockThisTurn);
//         creatureAnimator.AddAnyState("BlockStart", animState7);
//         creatureAnimator.AddAnyState("BlockEnd", animState8);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhantasmalGardener;

/// `_enlargeTriggers` (only feeds the creature's visual scale).
const ENLARGE_TRIGGERS: usize = 0;

const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 5);
const LASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 7, 7);
const FLAIL_DAMAGE: i32 = 1;
const FLAIL_REPEAT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 3);
const ENLARGE_STR: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);
const SKITTISH_AMOUNT: AscValue = AscValue::new(Ascension::ToughEnemies, 7, 6);

// DROPPED: CurrentScale: visual scale of the creature node.

impl Hooks<CreatureId> for PhantasmalGardener {}

/// `Creature.SlotName == name`
fn slot_is(g: &Game, me: CreatureId, name: &str) -> bool {
    let slot = g.creature(me).slot;
    if slot < 0 {
        return false;
    }
    g.combat().encounter.is_some_and(|e| e.def().slots.get(slot as usize).is_some_and(|s| *s == name))
}
fn is_first(g: &Game, me: CreatureId) -> bool {
    slot_is(g, me, "first")
}
fn is_second(g: &Game, me: CreatureId) -> bool {
    slot_is(g, me, "second")
}
fn is_third(g: &Game, me: CreatureId) -> bool {
    slot_is(g, me, "third")
}
fn is_fourth(g: &Game, me: CreatureId) -> bool {
    slot_is(g, me, "fourth")
}

impl MonsterBehavior for PhantasmalGardener {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let bite = b.mv("BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
            let lash = b.mv("LASH_MOVE", lash_move, vec![Intent::SingleAttack(LASH_DAMAGE.into())]);
            let flail = b.mv("FLAIL_MOVE", flail_move, vec![Intent::MultiAttack(FLAIL_DAMAGE.into(), FLAIL_REPEAT.into())]);
            let enlarge = b.mv("ENLARGE_MOVE", enlarge_move, vec![Intent::Buff]);
            let init = b.conditional("INIT_MOVE");
            b.cond(init, flail, is_first);
            b.cond(init, bite, is_second);
            b.cond(init, lash, is_third);
            b.cond(init, enlarge, is_fourth);
            b.follow(bite, lash);
            b.follow(lash, flail);
            b.follow(flail, enlarge);
            b.follow(enlarge, bite);
            b.initial(init);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        PowerCmd::apply(cx, PowerId::SkittishPower, me, Dec::from_i32(cx.asc(SKITTISH_AMOUNT)), Some(me), None)?;
        Ok(())
    }
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(BITE_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn lash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(LASH_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn flail_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(FLAIL_DAMAGE)).with_hit_count(cx.asc(FLAIL_REPEAT)).from_monster(me).execute(cx)?;
    Ok(())
}

fn enlarge_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(ENLARGE_STR)), Some(me), None)?;
    cx.monster_mut(me).state[ENLARGE_TRIGGERS] += 1;
    Ok(())
}
