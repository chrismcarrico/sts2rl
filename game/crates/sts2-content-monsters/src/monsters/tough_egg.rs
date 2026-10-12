// PORT-STATUS: done
//! `ToughEgg` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/ToughEgg.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, DeathSfx, TakeDamageSfxType, SetupSkins, AfterAddedToRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class ToughEgg : MonsterModel
// {
//     private bool _hatched;
//     private const string _hatchTrigger = "Hatch";
//     private const string _hatchSfx = "event:/sfx/enemy/enemy_attacks/tough_egg/tough_egg_hatch";
//     private static readonly string[] _eggOptions = new string[2] { "egg1", "egg2" };
//     private MonsterState? _afterHatchedState;
//     private bool _isHatched;
//     private Vector2? _hatchPos;
//     public override LocString Title
//     {
//         get
//         {
//             if (!_hatched)
//             {
//                 return MonsterModel.L10NMonsterLookup(Id.Entry + ".name");
//             }
//             return MonsterModel.L10NMonsterLookup("HATCHLING.name");
//         }
//     }
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 15, 14);
//     public override int MaxInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 19, 18);
//     public int HatchlingMinHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 20, 19);
//     public int HatchlingMaxHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 23, 22);
//     private static int NibbleDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 5, 4);
//     public override string DeathSfx
//     {
//         get
//         {
//             if (!_hatched)
//             {
//                 return "event:/sfx/enemy/enemy_attacks/tough_egg/tough_egg_die";
//             }
//             return "event:/sfx/enemy/enemy_attacks/tough_egg/hatchling_die";
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Slime;
//     public MonsterState? AfterHatchedState
//     {
//         get
//         {
//             return _afterHatchedState;
//         }
//         set
//         {
//             AssertMutable();
//             _afterHatchedState = value;
//         }
//     }
//     public bool IsHatched
//     {
//         get
//         {
//             return _isHatched;
//         }
//         set
//         {
//             AssertMutable();
//             _isHatched = value;
//         }
//     }
//     public Vector2? HatchPos
//     {
//         get
//         {
//             return _hatchPos;
//         }
//         set
//         {
//             AssertMutable();
//             _hatchPos = value;
//         }
//     }
//     public override void SetupSkins(MegaSprite spine, MegaSkeleton skeleton)
//     {
//         MegaSkin megaSkin = spine.NewSkin("custom-skin");
//         megaSkin.AddSkin(skeleton.GetData().FindSkin(Rng.NextItem(_eggOptions)));
//         skeleton.SetSkin(megaSkin);
//         skeleton.SetSlotsToSetupPose();
//     }
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         if (TestMode.IsOff && HatchPos.HasValue)
//         {
//             NCreature creatureNode = NCombatRoom.Instance.GetCreatureNode(Creature);
//             creatureNode.GlobalPosition = HatchPos.Value;
//         }
//         if (!IsHatched)
//         {
//             int num = ((CombatState.CurrentSide != CombatSide.Enemy) ? 1 : 2);
//             await PowerCmd.Apply<HatchPower>(new ThrowingPlayerChoiceContext(), Creature, num, Creature, null);
//         }
//         else
//         {
//             await Hatch();
//             MoveStateMachine?.ForceCurrentState(AfterHatchedState);
//         }
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("HATCH_MOVE", HatchMove, new SummonIntent());
//         MoveState moveState2 = (MoveState)(moveState.FollowUpState = new MoveState("NIBBLE_MOVE", NibbleMove, new SingleAttackIntent(NibbleDamage)));
//         moveState2.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState2);
//         AfterHatchedState = moveState2;
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task HatchMove(IReadOnlyList<Creature> targets)
//     {
//         IsHatched = true;
//         await PowerCmd.Remove<HatchPower>(Creature);
//         _hatched = true;
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/tough_egg/tough_egg_hatch");
//         List<PowerModel> list = Creature.Powers.Where((PowerModel p) => !(p is MinionPower)).ToList();
//         foreach (PowerModel item in list)
//         {
//             await PowerCmd.Remove(item);
//         }
//         await Hatch();
//     }
//     private async Task Hatch()
//     {
//         await CreatureCmd.TriggerAnim(Creature, "Hatch", 0.5f);
//         decimal amount = MegaCrit.Sts2.Core.Entities.Creatures.Creature.ScaleHpForMultiplayer(RunRng.Niche.NextInt(HatchlingMinHp, HatchlingMaxHp), CombatState.Encounter, Creature.CombatState.Players.Count, Creature.CombatState.Players[0].RunState.CurrentActIndex);
//         await CreatureCmd.SetMaxAndCurrentHp(Creature, amount);
//     }
//     private async Task NibbleMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(NibbleDamage).FromMonster(this).WithAttackerAnim("Attack", 0.2f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_bite")
//             .Execute(null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState nextState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState = new AnimState("hurt");
//         AnimState animState2 = new AnimState("attack");
//         AnimState state = new AnimState("die");
//         AnimState animState3 = new AnimState("egg_spawn");
//         AnimState nextState2 = new AnimState("egg_idle_loop", isLooping: true);
//         AnimState animState4 = new AnimState("egg_hurt");
//         AnimState state2 = new AnimState("egg_die");
//         AnimState animState5 = new AnimState("egg_hatch");
//         animState.NextState = nextState;
//         animState2.NextState = nextState;
//         animState3.NextState = nextState2;
//         animState5.NextState = nextState;
//         animState4.NextState = nextState2;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState3, controller);
//         creatureAnimator.AddAnyState("Hatch", animState5);
//         creatureAnimator.AddAnyState("Hit", animState4, () => !IsHatched);
//         creatureAnimator.AddAnyState("Dead", state2, () => !IsHatched);
//         creatureAnimator.AddAnyState("Hit", animState, () => IsHatched);
//         creatureAnimator.AddAnyState("Dead", state, () => IsHatched);
//         creatureAnimator.AddAnyState("Attack", animState2);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct ToughEgg;

/// `_hatched` (drives the title and death SFX only).
pub const HATCHED: usize = 0;
/// `_isHatched`
pub const IS_HATCHED: usize = 1;

const HATCHLING_MIN_HP: AscValue = AscValue::new(Ascension::ToughEnemies, 20, 19);
const HATCHLING_MAX_HP: AscValue = AscValue::new(Ascension::ToughEnemies, 23, 22);
const NIBBLE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 5, 4);

impl Hooks<CreatureId> for ToughEgg {}

impl MonsterBehavior for ToughEgg {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let hatch = b.mv("HATCH_MOVE", hatch_move, vec![Intent::Summon]);
            // `AfterHatchedState`
            let nibble = b.mv("NIBBLE_MOVE", nibble_move, vec![Intent::SingleAttack(NIBBLE_DAMAGE.into())]);
            b.follow(hatch, nibble);
            b.follow(nibble, nibble);
            b.initial(hatch);
        })
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        // `HatchPos` only positions the node.
        if cx.monster(me).state[IS_HATCHED] == 0 {
            let num = if cx.combat().side != CombatSide::Enemy { 1 } else { 2 };
            PowerCmd::apply(cx, PowerId::HatchPower, me, Dec::from_i32(num), Some(me), None)?;
        } else {
            // Unreachable in v0.107.1: nothing sets `IsHatched` before the egg is added.
            hatch(cx, me)?;
            // `MoveStateMachine?.ForceCurrentState(AfterHatchedState)` (`SetCurrentState`: the state
            // being left forgets that it was performed).
            let nibble = monster::graph_of(cx.g, me).index_of("NIBBLE_MOVE").expect("NIBBLE_MOVE");
            let m = cx.monster_mut(me);
            m.performed_at_least_once = false;
            m.current = Some(nibble);
        }
        Ok(())
    }
}

fn hatch_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_HATCHED] = 1;
    PowerCmd::remove_by_id(cx, me, PowerId::HatchPower)?;
    cx.monster_mut(me).state[HATCHED] = 1;
    let list: Vec<PowerRef> = cx.powers_of(me).filter(|&p| cx.power(p).id != PowerId::MinionPower).collect();
    for item in list {
        PowerCmd::remove(cx, item)?;
    }
    hatch(cx, me)
}

/// `Hatch()`
fn hatch(cx: &mut Cx, me: CreatureId) -> R {
    // `ScaleHpForMultiplayer` is the identity for one player.
    let (min, max) = (cx.asc(HATCHLING_MIN_HP), cx.asc(HATCHLING_MAX_HP));
    let amount = cx.rng(Stream::Niche).next_int_range(min, max);
    CreatureCmd::set_max_and_current_hp(cx, me, Dec::from_i32(amount))
}

fn nibble_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(NIBBLE_DAMAGE), 1)
}
