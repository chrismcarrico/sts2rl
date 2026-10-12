// PORT-STATUS: done
//! `KnowledgeDemon` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/KnowledgeDemon.cs`
//
// Other overrides: MinInitialHp, MaxInitialHp, BeforeRemovedFromRoom, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class KnowledgeDemon : MonsterModel
// {
//     public interface IChoosable
//     {
//         Task OnChosen();
//     }
//     private const string _knowledgeDemonCustomTrackName = "knowledge_demon_progress";
//     private const string _clapSfx = "event:/sfx/enemy/enemy_attacks/knowledge_demon/knowledge_demon_clap";
//     private const string _flameSfx = "event:/sfx/enemy/enemy_attacks/knowledge_demon/knowledge_demon_flame";
//     private const string _slapSfx = "event:/sfx/enemy/enemy_attacks/knowledge_demon/knowledge_demon_slap";
//     private static readonly LocString _curseOfKnowledgeStartLine = MonsterModel.L10NMonsterLookup("KNOWLEDGE_DEMON.moves.CURSE_OF_KNOWLEDGE.startLine");
//     private static readonly LocString _curseOfKnowledgeDoneLine = MonsterModel.L10NMonsterLookup("KNOWLEDGE_DEMON.moves.CURSE_OF_KNOWLEDGE.doneLine");
//     private static readonly int[] _disintegrationDamageValues = new int[3] { 6, 7, 8 };
//     private static readonly IReadOnlyList<IReadOnlyList<IChoosable>> _curseOfKnowledgeSets = new _003C_003Ez__ReadOnlyArray<IReadOnlyList<IChoosable>>(new IReadOnlyList<IChoosable>[3]
//     {
//         new _003C_003Ez__ReadOnlyArray<IChoosable>(new IChoosable[2]
//         {
//             ModelDb.Card<Disintegration>(),
//             ModelDb.Card<MindRot>()
//         }),
//         new _003C_003Ez__ReadOnlyArray<IChoosable>(new IChoosable[2]
//         {
//             ModelDb.Card<Disintegration>(),
//             ModelDb.Card<Sloth>()
//         }),
//         new _003C_003Ez__ReadOnlyArray<IChoosable>(new IChoosable[2]
//         {
//             ModelDb.Card<Disintegration>(),
//             ModelDb.Card<WasteAway>()
//         })
//     });
//     private int _curseOfKnowledgeCounter;
//     private const int _knowledgeOverwhelmingRepeat = 3;
//     private const int _ponderHeal = 30;
//     private bool _isBurnt;
//     private const string _mindRotTrigger = "MindRotTrigger";
//     private const string _lightAttackTrigger = "LightAttackTrigger";
//     private const string _mediumAttackTrigger = "MediumAttackTrigger";
//     private const string _heavyAttackTrigger = "HeavyAttackTrigger";
//     private const string _healTrigger = "HealTrigger";
//     private int CurseOfKnowledgeCounter
//     {
//         get
//         {
//             return _curseOfKnowledgeCounter;
//         }
//         set
//         {
//             AssertMutable();
//             _curseOfKnowledgeCounter = value;
//         }
//     }
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 399, 379);
//     public override int MaxInitialHp => MinInitialHp;
//     private int SlapDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 18, 17);
//     private int PonderDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 13, 11);
//     private int KnowledgeOverwhelmingDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int PonderStrength => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     public bool IsBurnt
//     {
//         get
//         {
//             return _isBurnt;
//         }
//         set
//         {
//             AssertMutable();
//             _isBurnt = value;
//         }
//     }
//     public override void BeforeRemovedFromRoom()
//     {
//         NRunMusicController.Instance?.UpdateMusicParameter("knowledge_demon_progress", 5f);
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("CURSE_OF_KNOWLEDGE_MOVE", CurseOfKnowledge, new DebuffIntent());
//         MoveState moveState2 = new MoveState("SLAP_MOVE", SlapMove, new SingleAttackIntent(SlapDamage));
//         MoveState moveState3 = new MoveState("KNOWLEDGE_OVERWHELMING_MOVE", KnowledgeOverwhelmingMove, new MultiAttackIntent(KnowledgeOverwhelmingDamage, 3));
//         MoveState moveState4 = new MoveState("PONDER_MOVE", PonderMove, new SingleAttackIntent(PonderDamage), new HealIntent(), new BuffIntent());
//         ConditionalBranchState conditionalBranchState = new ConditionalBranchState("CurseOfKnowledgeBranch");
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = conditionalBranchState;
//         conditionalBranchState.AddState(moveState, () => _curseOfKnowledgeCounter < 3);
//         conditionalBranchState.AddState(moveState2, () => _curseOfKnowledgeCounter >= 3);
//         list.Add(conditionalBranchState);
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState4);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task CurseOfKnowledge(IReadOnlyList<Creature> targets)
//     {
//         if (CurseOfKnowledgeCounter >= _curseOfKnowledgeSets.Count)
//         {
//             throw new InvalidOperationException($"There are no valid sets at this index {CurseOfKnowledgeCounter}");
//         }
//         TalkCmd.Play(_curseOfKnowledgeStartLine, Creature, VfxColor.Gold, VfxDuration.Standard);
//         await CreatureCmd.TriggerAnim(Creature, "MindRotTrigger", 1f);
//         List<Task> list = new List<Task>();
//         foreach (Creature target in targets)
//         {
//             list.Add(ChooseCurse(target));
//         }
//         await Task.WhenAll(list);
//         TalkCmd.Play(_curseOfKnowledgeDoneLine, Creature, VfxColor.Gold, VfxDuration.Standard);
//         CurseOfKnowledgeCounter++;
//     }
//     private async Task ChooseCurse(Creature target)
//     {
//         if (target.IsDead)
//         {
//             return;
//         }
//         int disintegrationDamage = _disintegrationDamageValues[CurseOfKnowledgeCounter];
//         List<CardModel> cards = _curseOfKnowledgeSets[CurseOfKnowledgeCounter].Select((IChoosable c) =>
//         {
//             CardModel cardModel2 = CombatState.CreateCard((CardModel)c, target.Player);
//             if (cardModel2 is Disintegration)
//             {
//                 cardModel2.DynamicVars["DisintegrationPower"].BaseValue = disintegrationDamage;
//             }
//             return cardModel2;
//         }).ToList();
//         CardModel cardModel = await CardSelectCmd.FromChooseACardScreen(new BlockingPlayerChoiceContext(), cards, target.Player);
//         if (cardModel != null)
//         {
//             await ((IChoosable)cardModel).OnChosen();
//         }
//     }
//     private async Task SlapMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(SlapDamage).FromMonster(this).WithAttackerAnim("MediumAttackTrigger", 0.5f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/knowledge_demon/knowledge_demon_slap")
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(null);
//     }
//     private async Task KnowledgeOverwhelmingMove(IReadOnlyList<Creature> targets)
//     {
//         IsBurnt = true;
//         NRunMusicController.Instance?.UpdateMusicParameter("knowledge_demon_progress", 1f);
//         await DamageCmd.Attack(KnowledgeOverwhelmingDamage).WithHitCount(3).FromMonster(this)
//             .WithAttackerAnim("HeavyAttackTrigger", 0.85f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/knowledge_demon/knowledge_demon_clap")
//             .OnlyPlayAnimOnce()
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(null);
//     }
//     private async Task PonderMove(IReadOnlyList<Creature> targets)
//     {
//         await CreatureCmd.TriggerAnim(Creature, "HealTrigger", 1.8f);
//         NRunMusicController.Instance?.UpdateMusicParameter("knowledge_demon_progress", 2f);
//         IsBurnt = false;
//         await DamageCmd.Attack(PonderDamage).FromMonster(this).WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(null);
//         await CreatureCmd.Heal(Creature, 30 * Creature.CombatState.Players.Count);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, PonderStrength, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("attack_light");
//         AnimState animState3 = new AnimState("attack_medium");
//         AnimState animState4 = new AnimState("attack_heavy");
//         AnimState animState5 = new AnimState("brain_rot");
//         AnimState animState6 = new AnimState("heal");
//         AnimState nextState = new AnimState("burnt_loop", isLooping: true);
//         AnimState animState7 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState8 = new AnimState("hurt_burnt");
//         AnimState state2 = new AnimState("die_burnt");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = nextState;
//         animState5.NextState = animState;
//         animState6.NextState = animState;
//         animState7.NextState = animState;
//         animState8.NextState = nextState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("LightAttackTrigger", animState2);
//         creatureAnimator.AddAnyState("MediumAttackTrigger", animState3);
//         creatureAnimator.AddAnyState("HeavyAttackTrigger", animState4);
//         creatureAnimator.AddAnyState("MindRotTrigger", animState5);
//         creatureAnimator.AddAnyState("HealTrigger", animState6);
//         creatureAnimator.AddAnyState("Dead", state, () => !_isBurnt);
//         creatureAnimator.AddAnyState("Hit", animState7, () => !_isBurnt);
//         creatureAnimator.AddAnyState("Dead", state2, () => _isBurnt);
//         creatureAnimator.AddAnyState("Hit", animState8, () => _isBurnt);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct KnowledgeDemon;

/// `_curseOfKnowledgeCounter`
pub const CURSE_OF_KNOWLEDGE_COUNTER: usize = 0;
/// `_isBurnt` (only read by the animator; kept because it is cheap).
pub const IS_BURNT: usize = 1;

/// `_disintegrationDamageValues`
const DISINTEGRATION_DAMAGE_VALUES: [i32; 3] = [6, 7, 8];
/// `_curseOfKnowledgeSets`: each card with the power its `IChoosable.OnChosen()` applies
/// (the power's var on the card has the same name as the power).
const CURSE_OF_KNOWLEDGE_SETS: [[(CardId, PowerId, Var); 2]; 3] = [
    [(CardId::Disintegration, PowerId::DisintegrationPower, Var::DisintegrationPower), (CardId::MindRot, PowerId::MindRotPower, Var::MindRotPower)],
    [(CardId::Disintegration, PowerId::DisintegrationPower, Var::DisintegrationPower), (CardId::Sloth, PowerId::SlothPower, Var::SlothPower)],
    [(CardId::Disintegration, PowerId::DisintegrationPower, Var::DisintegrationPower), (CardId::WasteAway, PowerId::WasteAwayPower, Var::WasteAwayPower)],
];
const KNOWLEDGE_OVERWHELMING_REPEAT: i32 = 3;
const PONDER_HEAL: i32 = 30;

const SLAP_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 18, 17);
const PONDER_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 13, 11);
const KNOWLEDGE_OVERWHELMING_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const PONDER_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

impl Hooks<CreatureId> for KnowledgeDemon {}

fn counter_below_3(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[CURSE_OF_KNOWLEDGE_COUNTER] < 3
}
fn counter_at_least_3(g: &Game, me: CreatureId) -> bool {
    g.monster(me).state[CURSE_OF_KNOWLEDGE_COUNTER] >= 3
}

impl MonsterBehavior for KnowledgeDemon {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let curse = b.mv("CURSE_OF_KNOWLEDGE_MOVE", curse_of_knowledge, vec![Intent::Debuff]);
            let slap = b.mv("SLAP_MOVE", slap_move, vec![Intent::SingleAttack(SLAP_DAMAGE.into())]);
            let overwhelming = b.mv(
                "KNOWLEDGE_OVERWHELMING_MOVE",
                knowledge_overwhelming_move,
                vec![Intent::MultiAttack(KNOWLEDGE_OVERWHELMING_DAMAGE.into(), KNOWLEDGE_OVERWHELMING_REPEAT.into())],
            );
            let ponder = b.mv("PONDER_MOVE", ponder_move, vec![Intent::SingleAttack(PONDER_DAMAGE.into()), Intent::Heal, Intent::Buff]);
            let branch = b.conditional("CurseOfKnowledgeBranch");
            b.follow(curse, slap);
            b.follow(slap, overwhelming);
            b.follow(overwhelming, ponder);
            b.follow(ponder, branch);
            b.cond(branch, curse, counter_below_3);
            b.cond(branch, slap, counter_at_least_3);
            b.initial(curse);
        })
    }
    // DROPPED: BeforeRemovedFromRoom: music parameter.
}

fn curse_of_knowledge(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    let counter = cx.monster(me).state[CURSE_OF_KNOWLEDGE_COUNTER];
    assert!((counter as usize) < CURSE_OF_KNOWLEDGE_SETS.len(), "There are no valid sets at this index {counter}");
    for &target in targets {
        choose_curse(cx, me, target)?;
    }
    cx.monster_mut(me).state[CURSE_OF_KNOWLEDGE_COUNTER] += 1;
    Ok(())
}

/// `ChooseCurse(target)`
fn choose_curse(cx: &mut Cx, me: CreatureId, target: CreatureId) -> R {
    if cx.is_dead(target) {
        return Ok(());
    }
    let counter = cx.monster(me).state[CURSE_OF_KNOWLEDGE_COUNTER] as usize;
    let disintegration_damage = DISINTEGRATION_DAMAGE_VALUES[counter];
    let set = CURSE_OF_KNOWLEDGE_SETS[counter];
    let mut cards: Vec<CardUid> = Vec::with_capacity(set.len());
    for (id, _, _) in set {
        let card = combat::create_card(cx.g, id);
        if id == CardId::Disintegration {
            cx.card_mut(card).set_var(Var::DisintegrationPower, Dec::from_i32(disintegration_damage));
        }
        cards.push(card);
    }
    let chosen = CardSelectCmd::from_choose_a_card_screen(cx, &cards, false)?;
    if let Some(card) = chosen {
        // `((IChoosable)cardModel).OnChosen()`: every implementation (Disintegration, MindRot, Sloth,
        // WasteAway) is `PowerCmd.Apply<XPower>(ctx, Owner.Creature, DynamicVars["XPower"], Owner.Creature, this)`.
        // Disintegration passes `BaseValue`, the others `IntValue`.
        let (_, power, var) = set[cards.iter().position(|c| *c == card).expect("chosen card")];
        let amount = if power == PowerId::DisintegrationPower { cx.card(card).var(var) } else { Dec::from_i32(cx.card(card).var_int(var)) };
        let player = cx.player_creature();
        PowerCmd::apply(cx, power, player, amount, Some(player), Some(card))?;
    }
    Ok(())
}

fn slap_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(SLAP_DAMAGE), 1)
}

fn knowledge_overwhelming_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_BURNT] = 1;
    multi_attack(cx, me, cx.asc(KNOWLEDGE_OVERWHELMING_DAMAGE), KNOWLEDGE_OVERWHELMING_REPEAT)
}

fn ponder_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_BURNT] = 0;
    multi_attack(cx, me, cx.asc(PONDER_DAMAGE), 1)?;
    // `30 * Creature.CombatState.Players.Count`
    CreatureCmd::heal(cx, me, Dec::from_i32(PONDER_HEAL))?;
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(PONDER_STRENGTH)), Some(me), None)?;
    Ok(())
}
