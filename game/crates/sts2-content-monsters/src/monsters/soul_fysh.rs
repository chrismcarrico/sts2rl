// PORT-STATUS: done
//! `SoulFysh` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/SoulFysh.cs`
//
// Hooks overridden in C#: AfterDeath, AfterCardChangedPilesLate
// Other overrides: HurtSfx, MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class SoulFysh : MonsterModel
// {
//     private const string _soulFyshCustomTrackName = "soulfysh_progress";
//     private const string _beckonCustomTrackName = "beckon";
//     private const string _intangibleSfx = "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_intangible";
//     private const string _beckonSfx = "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_beckon";
//     private const string _waveSfx = "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_wave";
//     private const string _reappearSfx = "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_reappear";
//     private const string _attackBeckonTrigger = "AttackBeckon";
//     private const string _intangibleStartTrigger = "IntangibleStart";
//     private const string _attackDebuffTrigger = "AttackDebuffTrigger";
//     private const string _beckonTrigger = "Beckon";
//     private bool _isInvisible;
//     public override string HurtSfx => "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_hurt";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 221, 211);
//     public override int MaxInitialHp => MinInitialHp;
//     private int DeGasDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 17, 16);
//     private int ScreamDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 15, 13);
//     private int GazeDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 8, 7);
//     private int BeckonMoveAmount => 2;
//     private int GazeMoveAmount => 1;
//     private int ScreamMoveAmount => 3;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Magic;
//     public bool IsInvisible
//     {
//         get
//         {
//             return _isInvisible;
//         }
//         set
//         {
//             AssertMutable();
//             _isInvisible = value;
//         }
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter("soulfysh_progress", 5f);
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardChangedPilesLate(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         if (LocalContext.GetMe(Creature.CombatState) != card.Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(card is Beckon))
//         {
//             return Task.CompletedTask;
//         }
//         if (CombatManager.Instance.IsOverOrEnding)
//         {
//             return Task.CompletedTask;
//         }
//         bool flag = card.Owner.PlayerCombatState.Hand.Cards.Any((CardModel c) => c is Beckon);
//         NRunMusicController.Instance?.UpdateMusicParameter("beckon", flag ? 1 : 0);
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("BECKON_MOVE", BeckonMove, new StatusIntent(BeckonMoveAmount));
//         MoveState moveState2 = new MoveState("DE_GAS_MOVE", DeGasMove, new SingleAttackIntent(DeGasDamage));
//         MoveState moveState3 = new MoveState("GAZE_MOVE", GazeMove, new SingleAttackIntent(GazeDamage), new StatusIntent(GazeMoveAmount));
//         MoveState moveState4 = new MoveState("FADE_MOVE", FadeMove, new BuffIntent());
//         MoveState moveState5 = new MoveState("SCREAM_MOVE", ScreamMove, new SingleAttackIntent(ScreamDamage), new DebuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState5);
//         list.Add(moveState4);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task BeckonMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_beckon");
//         await CreatureCmd.TriggerAnim(Creature, "Beckon", 0f);
//         await Cmd.Wait(0.3f);
//         VfxCmd.PlayOnCreatureCenter(Creature, "vfx/vfx_spooky_scream");
//         await Cmd.CustomScaledWait(0f, 0.3f);
//         foreach (Creature target in targets)
//         {
//             Player player = target.Player ?? target.PetOwner;
//             CardPileAddResult[] statusCards = new CardPileAddResult[BeckonMoveAmount];
//             CardModel card = CombatState.CreateCard<Beckon>(player);
//             CardPileAddResult[] array = statusCards;
//             array[0] = await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Draw, null, CardPilePosition.Random);
//             CardModel card2 = CombatState.CreateCard<Beckon>(player);
//             array = statusCards;
//             array[1] = await CardPileCmd.AddGeneratedCardToCombat(card2, PileType.Discard, null);
//             if (LocalContext.IsMe(player))
//             {
//                 CardCmd.PreviewCardPileAdd(statusCards);
//                 await Cmd.Wait(1f);
//             }
//         }
//     }
//     private async Task GazeMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(GazeDamage).FromMonster(this).WithAttackerAnim("AttackBeckon", 0.6f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_beckon")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         foreach (Creature target in targets)
//         {
//             Player player = target.Player ?? target.PetOwner;
//             CardPileAddResult[] statusCards = new CardPileAddResult[1];
//             CardModel card = CombatState.CreateCard<Beckon>(player);
//             CardPileAddResult[] array = statusCards;
//             array[0] = await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Discard, null);
//             if (LocalContext.IsMe(player))
//             {
//                 CardCmd.PreviewCardPileAdd(statusCards);
//                 await Cmd.Wait(1f);
//             }
//         }
//     }
//     private async Task DeGasMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(DeGasDamage).FromMonster(this).WithAttackerAnim("Attack", 0.45f)
//             .WithAttackerFx(null, AttackSfx)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//     }
//     private async Task ScreamMove(IReadOnlyList<Creature> targets)
//     {
//         IsInvisible = false;
//         NRunMusicController.Instance?.UpdateMusicParameter("soulfysh_progress", 2f);
//         await DamageCmd.Attack(ScreamDamage).FromMonster(this).WithAttackerAnim("AttackDebuffTrigger", 0.65f)
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_wave")
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(null);
//         await PowerCmd.Apply<VulnerablePower>(new ThrowingPlayerChoiceContext(), targets, ScreamMoveAmount, Creature, null);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_reappear");
//     }
//     private async Task FadeMove(IReadOnlyList<Creature> targets)
//     {
//         IsInvisible = true;
//         NRunMusicController.Instance?.UpdateMusicParameter("soulfysh_progress", 1f);
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/soul_fysh/soul_fysh_intangible");
//         await CreatureCmd.TriggerAnim(Creature, "IntangibleStart", 0.8f);
//         await PowerCmd.Apply<IntangiblePower>(new ThrowingPlayerChoiceContext(), Creature, 2m, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState2 = new AnimState("cast");
//         AnimState animState3 = new AnimState("attack_heavy");
//         AnimState animState4 = new AnimState("attack_beckon");
//         AnimState animState5 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         AnimState animState6 = new AnimState("beckon");
//         AnimState nextState = new AnimState("intangible_loop", isLooping: true);
//         AnimState animState7 = new AnimState("intangible_start");
//         AnimState animState8 = new AnimState("intangible_end");
//         AnimState animState9 = new AnimState("hurt_intangible");
//         AnimState state2 = new AnimState("die_intangible");
//         AnimState animState10 = new AnimState("attack_debuff");
//         animState2.NextState = animState;
//         animState3.NextState = animState;
//         animState4.NextState = animState;
//         animState5.NextState = animState;
//         animState6.NextState = animState;
//         animState7.NextState = nextState;
//         animState9.NextState = nextState;
//         animState10.NextState = animState8;
//         animState8.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState2);
//         creatureAnimator.AddAnyState("Attack", animState3);
//         creatureAnimator.AddAnyState("AttackBeckon", animState4);
//         creatureAnimator.AddAnyState("Beckon", animState6);
//         creatureAnimator.AddAnyState("IntangibleStart", animState7);
//         creatureAnimator.AddAnyState("AttackDebuffTrigger", animState10);
//         creatureAnimator.AddAnyState("Dead", state, () => !IsInvisible);
//         creatureAnimator.AddAnyState("Hit", animState5, () => !IsInvisible);
//         creatureAnimator.AddAnyState("Dead", state2, () => IsInvisible);
//         creatureAnimator.AddAnyState("Hit", animState9, () => IsInvisible);
//         return creatureAnimator;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SoulFysh;

/// `_isInvisible` (only the animator reads it).
const IS_INVISIBLE: usize = 0;

const DE_GAS_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 17, 16);
const SCREAM_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 15, 13);
const GAZE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 8, 7);
const BECKON_MOVE_AMOUNT: i32 = 2;
const GAZE_MOVE_AMOUNT: i32 = 1;
const SCREAM_MOVE_AMOUNT: i32 = 3;

// DROPPED(AfterDeath): music parameter only.
// DROPPED(AfterCardChangedPilesLate): music parameter only.
// MP-OK: `if (LocalContext.GetMe(Creature.CombatState) != card.Owner) return;` in AfterCardChangedPilesLate: music only.
impl Hooks<CreatureId> for SoulFysh {}

impl MonsterBehavior for SoulFysh {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let beckon = b.mv("BECKON_MOVE", beckon_move, vec![Intent::Status(BECKON_MOVE_AMOUNT.into())]);
            let de_gas = b.mv("DE_GAS_MOVE", de_gas_move, vec![Intent::SingleAttack(DE_GAS_DAMAGE.into())]);
            let gaze = b.mv("GAZE_MOVE", gaze_move, vec![Intent::SingleAttack(GAZE_DAMAGE.into()), Intent::Status(GAZE_MOVE_AMOUNT.into())]);
            let fade = b.mv("FADE_MOVE", fade_move, vec![Intent::Buff]);
            let scream = b.mv("SCREAM_MOVE", scream_move, vec![Intent::SingleAttack(SCREAM_DAMAGE.into()), Intent::Debuff]);
            b.follow(beckon, de_gas);
            b.follow(de_gas, gaze);
            b.follow(gaze, fade);
            b.follow(fade, scream);
            b.follow(scream, beckon);
            b.initial(beckon);
        })
    }
}

fn beckon_move(cx: &mut Cx, _me: CreatureId, targets: &[CreatureId]) -> R {
    for &target in targets {
        // MP: `Player player = target.Player ?? target.PetOwner`
        let player = cx.controller_of(target).expect("a move target is a player or a pet");
        // One Beckon at a random spot of the draw pile, one into the discard pile (creator: null).
        let card = combat::create_card(cx.g, player, CardId::Beckon);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Draw, false, CardPilePosition::Random)?;
        let card2 = combat::create_card(cx.g, player, CardId::Beckon);
        CardPileCmd::add_generated_card_to_combat(cx, card2, PileType::Discard, false, CardPilePosition::Bottom)?;
        // MP-OK: `if (LocalContext.IsMe(player)) PreviewCardPileAdd(...)`: preview only.
    }
    Ok(())
}

fn gaze_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(GAZE_DAMAGE))).from_monster(me).execute(cx)?;
    for &target in targets {
        // MP: `Player player = target.Player ?? target.PetOwner`
        let player = cx.controller_of(target).expect("a move target is a player or a pet");
        let card = combat::create_card(cx.g, player, CardId::Beckon);
        CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Discard, false, CardPilePosition::Bottom)?;
        // MP-OK: `if (LocalContext.IsMe(player)) PreviewCardPileAdd(...)`: preview only.
    }
    Ok(())
}

fn de_gas_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    DamageCmd::attack(Dec::from_i32(cx.asc(DE_GAS_DAMAGE))).from_monster(me).execute(cx)?;
    Ok(())
}

fn scream_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_INVISIBLE] = 0;
    DamageCmd::attack(Dec::from_i32(cx.asc(SCREAM_DAMAGE))).from_monster(me).execute(cx)?;
    PowerCmd::apply_all(cx, PowerId::VulnerablePower, targets, Dec::from_i32(SCREAM_MOVE_AMOUNT), Some(me), None)?;
    Ok(())
}

fn fade_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    cx.monster_mut(me).state[IS_INVISIBLE] = 1;
    PowerCmd::apply(cx, PowerId::IntangiblePower, me, dec!(2), Some(me), None)?;
    Ok(())
}
