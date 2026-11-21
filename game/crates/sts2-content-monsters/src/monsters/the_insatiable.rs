// PORT-STATUS: done
//! `TheInsatiable` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/TheInsatiable.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, GenerateMoveStateMachine, GenerateAnimator, GenerateBestiaryMoveList
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class TheInsatiable : MonsterModel
// {
//     private const int _liquifyStatusDrawCount = 3;
//     private const int _liquifyStatusDiscardCount = 3;
//     private const int _thrashRepeat = 2;
//     private const string _liquifySandTrigger = "LiquifySand";
//     private const string _salivateTrigger = "Salivate";
//     private const string _biteTrigger = "Bite";
//     private const string _thrashTrigger = "Thrash";
//     public const string eatPlayerTrigger = "EatPlayerTrigger";
//     public const string finisherSfx = "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_finisher";
//     private const string _liquifyGroundSfx = "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_liquify_ground";
//     private const string _lungingBiteSfx = "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_lunging_bite";
//     private const string _salivateSfx = "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_salivate";
//     private const string _thrashSfx = "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_thrash";
//     private bool _hasLiquified;
//     public static string TheInsatiableTrackName => "insatiable_progress";
//     public static string EatPlayerAnim => "eat_player";
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 341, 321);
//     public override int MaxInitialHp => MinInitialHp;
//     private int ThrashDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 9, 8);
//     private int BiteDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 31, 28);
//     private int SalivateStrength => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 3, 2);
//     private bool HasLiquified
//     {
//         get
//         {
//             return _hasLiquified;
//         }
//         set
//         {
//             AssertMutable();
//             _hasLiquified = value;
//         }
//     }
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Insect;
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter(TheInsatiableTrackName, 10f);
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("LIQUIFY_GROUND_MOVE", LiquifyMove, new BuffIntent(), new StatusIntent(6));
//         MoveState moveState2 = new MoveState("THRASH_MOVE", ThrashMove, new MultiAttackIntent(ThrashDamage, 2));
//         MoveState moveState3 = new MoveState("THRASH_MOVE_2", ThrashMove, new MultiAttackIntent(ThrashDamage, 2));
//         MoveState moveState4 = new MoveState("LUNGING_BITE_MOVE", BiteMove, new SingleAttackIntent(BiteDamage));
//         MoveState moveState5 = new MoveState("SALIVATE_MOVE", SalivateMove, new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState4;
//         moveState4.FollowUpState = moveState5;
//         moveState5.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState2;
//         list.Add(moveState);
//         list.Add(moveState4);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         list.Add(moveState5);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task LiquifyMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_liquify_ground");
//         await CreatureCmd.TriggerAnim(Creature, "LiquifySand", 0f);
//         await Cmd.Wait(0.5f);
//         VfxCmd.PlayOnCreatureCenter(Creature, "vfx/vfx_scream");
//         await Cmd.Wait(0.75f);
//         foreach (Creature target in targets)
//         {
//             SandpitPower sandpitPower = (SandpitPower)ModelDb.Power<SandpitPower>().ToMutable();
//             sandpitPower.Target = target;
//             await PowerCmd.Apply(new ThrowingPlayerChoiceContext(), sandpitPower, Creature, 4m, Creature, null);
//         }
//         foreach (Creature target2 in targets)
//         {
//             Player player = target2.Player ?? target2.PetOwner;
//             List<CardPileAddResult> statusCards = new List<CardPileAddResult>();
//             for (int i = 0; i < 6; i++)
//             {
//                 CardModel card = CombatState.CreateCard<FranticEscape>(player);
//                 PileType newPileType = ((i < 3) ? PileType.Draw : PileType.Discard);
//                 List<CardPileAddResult> list = statusCards;
//                 list.Add(await CardPileCmd.AddGeneratedCardToCombat(card, newPileType, null, CardPilePosition.Random));
//             }
//             if (LocalContext.IsMe(player))
//             {
//                 CardCmd.PreviewCardPileAdd(statusCards);
//                 await Cmd.Wait(1f);
//             }
//         }
//         HasLiquified = true;
//     }
//     private async Task ThrashMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(ThrashDamage).WithHitCount(2).FromMonster(this)
//             .WithHitFx("vfx/vfx_scratch")
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_thrash")
//             .WithAttackerAnim("Thrash", 0.3f)
//             .OnlyPlayAnimOnce()
//             .Execute(null);
//     }
//     private async Task BiteMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(BiteDamage).FromMonster(this).WithAttackerAnim("Bite", 0.25f)
//             .OnlyPlayAnimOnce()
//             .WithHitFx("vfx/vfx_bite")
//             .WithAttackerFx(null, "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_lunging_bite")
//             .Execute(null);
//     }
//     private async Task SalivateMove(IReadOnlyList<Creature> targets)
//     {
//         SfxCmd.Play("event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_salivate");
//         await CreatureCmd.TriggerAnim(Creature, "Salivate", 0.5f);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, SalivateStrength, Creature, null);
//     }
//     public override CreatureAnimator GenerateAnimator(MegaSprite controller)
//     {
//         AnimState animState = new AnimState("intro_loop", isLooping: true);
//         AnimState animState2 = new AnimState("liquify_sand");
//         AnimState nextState = new AnimState("idle_loop", isLooping: true);
//         AnimState animState3 = new AnimState("salivate");
//         AnimState animState4 = new AnimState("attack_thrash");
//         AnimState animState5 = new AnimState("attack_bite");
//         AnimState animState6 = new AnimState(EatPlayerAnim);
//         AnimState animState7 = new AnimState("intro_hurt");
//         AnimState animState8 = new AnimState("hurt");
//         AnimState state = new AnimState("die");
//         animState2.NextState = nextState;
//         animState3.NextState = nextState;
//         animState4.NextState = nextState;
//         animState5.NextState = nextState;
//         animState8.NextState = nextState;
//         animState6.NextState = nextState;
//         animState7.NextState = animState;
//         CreatureAnimator creatureAnimator = new CreatureAnimator(animState, controller);
//         creatureAnimator.AddAnyState("Cast", animState3);
//         creatureAnimator.AddAnyState("Attack", animState4);
//         creatureAnimator.AddAnyState("Dead", state);
//         creatureAnimator.AddAnyState("EatPlayerTrigger", animState6);
//         creatureAnimator.AddAnyState("LiquifySand", animState2);
//         creatureAnimator.AddAnyState("Salivate", animState3);
//         creatureAnimator.AddAnyState("Thrash", animState4);
//         creatureAnimator.AddAnyState("Bite", animState5);
//         creatureAnimator.AddAnyState("Hit", animState7, () => !HasLiquified);
//         creatureAnimator.AddAnyState("Hit", animState8, () => HasLiquified);
//         return creatureAnimator;
//     }
//     public override List<BestiaryMonsterMove> GenerateBestiaryMoveList(NCreatureVisuals? creatureVisuals)
//     {
//         List<BestiaryMonsterMove> list = base.GenerateBestiaryMoveList(creatureVisuals);
//         list.Insert(4, BestiaryMonsterMove.FromAnim(new LocString("monsters", "THE_INSATIABLE.moves.DEVOUR.title"), EatPlayerAnim, "event:/sfx/enemy/enemy_attacks/the_insatiable/the_insatiable_finisher"));
//         return list;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::monster::multi_attack;

pub struct TheInsatiable;

/// `_hasLiquified` (written, never read by gameplay).
pub const HAS_LIQUIFIED: usize = 0;

const LIQUIFY_STATUS_DRAW_COUNT: i32 = 3;
const LIQUIFY_STATUS_DISCARD_COUNT: i32 = 3;
const THRASH_REPEAT: i32 = 2;
const THRASH_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 9, 8);
const BITE_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 31, 28);
const SALIVATE_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 3, 2);

// DROPPED(AfterDeath): music parameter only.
impl Hooks<CreatureId> for TheInsatiable {}

impl MonsterBehavior for TheInsatiable {
    fn graph(&self, _g: &Game, _me: CreatureId) -> &'static MoveGraph {
        graph!(|b| {
            let liquify = b.mv("LIQUIFY_GROUND_MOVE", liquify_move, vec![Intent::Buff, Intent::Status((LIQUIFY_STATUS_DRAW_COUNT + LIQUIFY_STATUS_DISCARD_COUNT).into())]);
            let thrash = b.mv("THRASH_MOVE", thrash_move, vec![Intent::MultiAttack(THRASH_DAMAGE.into(), THRASH_REPEAT.into())]);
            let thrash2 = b.mv("THRASH_MOVE_2", thrash_move, vec![Intent::MultiAttack(THRASH_DAMAGE.into(), THRASH_REPEAT.into())]);
            let bite = b.mv("LUNGING_BITE_MOVE", bite_move, vec![Intent::SingleAttack(BITE_DAMAGE.into())]);
            let salivate = b.mv("SALIVATE_MOVE", salivate_move, vec![Intent::Buff]);
            b.follow(liquify, thrash);
            b.follow(thrash, bite);
            b.follow(bite, salivate);
            b.follow(salivate, thrash2);
            b.follow(thrash2, thrash);
            b.initial(liquify);
        })
    }
}

fn liquify_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    for &target in targets {
        // `(SandpitPower)ModelDb.Power<SandpitPower>().ToMutable()` with `Target = target`
        let sandpit = PowerCmd::new_instance(cx.g, PowerId::SandpitPower, me);
        cx.power_mut(sandpit).target = Some(target);
        PowerCmd::apply_instance(cx, sandpit, me, dec!(4), Some(me), None)?;
    }
    for &target2 in targets {
        // MP: `Player player = target2.Player ?? target2.PetOwner`
        let player = cx.controller_of(target2).expect("a move target is a player or a pet");
        for i in 0..(LIQUIFY_STATUS_DRAW_COUNT + LIQUIFY_STATUS_DISCARD_COUNT) {
            let card = combat::create_card(cx.g, player, CardId::FranticEscape);
            let new_pile_type = if i < LIQUIFY_STATUS_DRAW_COUNT { PileType::Draw } else { PileType::Discard };
            CardPileCmd::add_generated_card_to_combat(cx, card, new_pile_type, false, CardPilePosition::Random)?;
        }
        // MP-OK: `if (LocalContext.IsMe(player)) PreviewCardPileAdd(...)`: preview only.
    }
    cx.monster_mut(me).state[HAS_LIQUIFIED] = 1;
    Ok(())
}

fn thrash_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(THRASH_DAMAGE), THRASH_REPEAT)
}

fn bite_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(BITE_DAMAGE), 1)
}

fn salivate_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(cx.asc(SALIVATE_STRENGTH)), Some(me), None)?;
    Ok(())
}
