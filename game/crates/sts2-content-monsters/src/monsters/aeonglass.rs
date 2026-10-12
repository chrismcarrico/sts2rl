// PORT-STATUS: done
//! `Aeonglass` (monster). C# source: `src/MegaCrit.Sts2.Core.Models.Monsters/Aeonglass.cs`
//
// Hooks overridden in C#: AfterDeath, AfterCardGeneratedForCombat
// Other overrides: MinInitialHp, MaxInitialHp, TakeDamageSfxType, AfterAddedToRoom, GenerateMoveStateMachine
//
// namespace MegaCrit.Sts2.Core.Models.Monsters;
// public sealed class Aeonglass : MonsterModel
// {
//     private const string _aeonglassTrackName = "queen_progress";
//     private int _additionalStrength;
//     private int _witherUpgradeCount;
//     public override int MinInitialHp => AscensionHelper.GetValueIfAscension(AscensionLevel.ToughEnemies, 535, 512);
//     public override int MaxInitialHp => MinInitialHp;
//     public override DamageSfxType TakeDamageSfxType => DamageSfxType.Stone;
//     private int EbbDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 32, 26);
//     private int EbbBlock => 33;
//     private int EyeLasersDamage => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 12, 11);
//     private int EyeLasersRepeat => 2;
//     private int IncreasingIntensityBaseStrength => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 4, 3);
//     private int WitherAmount => AscensionHelper.GetValueIfAscension(AscensionLevel.DeadlyEnemies, 2, 1);
//     private int AdditionalStrength
//     {
//         get
//         {
//             return _additionalStrength;
//         }
//         set
//         {
//             AssertMutable();
//             _additionalStrength = value;
//         }
//     }
//     public int WitherUpgradeCount
//     {
//         get
//         {
//             return _witherUpgradeCount;
//         }
//         set
//         {
//             AssertMutable();
//             _witherUpgradeCount = value;
//         }
//     }
//     private int IncreasingIntensityTotalStrength => IncreasingIntensityBaseStrength + AdditionalStrength;
//     public override async Task AfterAddedToRoom()
//     {
//         await base.AfterAddedToRoom();
//         NRunMusicController.Instance?.UpdateMusicParameter("queen_progress", 1f);
//         foreach (Creature item in Creature.CombatState.GetOpponentsOf(Creature))
//         {
//             WitheringPresencePower witheringPresencePower = (WitheringPresencePower)ModelDb.Power<WitheringPresencePower>().ToMutable();
//             witheringPresencePower.Target = item;
//             await PowerCmd.Apply(new ThrowingPlayerChoiceContext(), witheringPresencePower, Creature, 6m, Creature, null);
//         }
//         await PowerCmd.Apply<ArtifactPower>(new ThrowingPlayerChoiceContext(), Creature, 3m, Creature, null);
//     }
//     public override Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Creature)
//         {
//             return Task.CompletedTask;
//         }
//         NRunMusicController.Instance?.UpdateMusicParameter("queen_progress", 5f);
//         return Task.CompletedTask;
//     }
//     protected override MonsterMoveStateMachine GenerateMoveStateMachine()
//     {
//         List<MonsterState> list = new List<MonsterState>();
//         MoveState moveState = new MoveState("EBB_MOVE", EbbMove, new SingleAttackIntent(EbbDamage), new DefendIntent());
//         MoveState moveState2 = new MoveState("EYE_LASERS_MOVE", EyeLasersMove, new MultiAttackIntent(EyeLasersDamage, EyeLasersRepeat));
//         MoveState moveState3 = new MoveState("INCREASING_INTENSITY_MOVE", IncreasingIntensityMove, new StatusIntent(WitherAmount), new BuffIntent());
//         moveState.FollowUpState = moveState2;
//         moveState2.FollowUpState = moveState3;
//         moveState3.FollowUpState = moveState;
//         list.Add(moveState);
//         list.Add(moveState2);
//         list.Add(moveState3);
//         return new MonsterMoveStateMachine(list, moveState);
//     }
//     private async Task EbbMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(EbbDamage).FromMonster(this).WithAttackerAnim("Attack", 0.15f)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//         await CreatureCmd.GainBlock(Creature, EbbBlock, ValueProp.Move, null);
//     }
//     private async Task EyeLasersMove(IReadOnlyList<Creature> targets)
//     {
//         await DamageCmd.Attack(EyeLasersDamage).FromMonster(this).WithHitCount(EyeLasersRepeat)
//             .WithAttackerAnim("Attack", 0.15f)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(null);
//     }
//     private async Task IncreasingIntensityMove(IReadOnlyList<Creature> targets)
//     {
//         foreach (Creature target in targets)
//         {
//             if (target.Player?.PlayerCombatState == null)
//             {
//                 continue;
//             }
//             foreach (CardModel allCard in target.Player.PlayerCombatState.AllCards)
//             {
//                 if (allCard is Wither wither)
//                 {
//                     wither.FakeUpgrade();
//                 }
//             }
//         }
//         WitherUpgradeCount++;
//         await CardPileCmd.AddToCombatAndPreview<Wither>(targets, PileType.Discard, WitherAmount, null);
//         await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Creature, IncreasingIntensityTotalStrength, Creature, null);
//         AdditionalStrength++;
//     }
//     public override Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (!(card is Wither wither))
//         {
//             return Task.CompletedTask;
//         }
//         MatchWitherToUpgradeCount(wither);
//         return Task.CompletedTask;
//     }
//     public void MatchWitherToUpgradeCount(Wither wither)
//     {
//         for (int i = 0; i < WitherUpgradeCount; i++)
//         {
//             wither.FakeUpgrade();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_monsters_glory::wither_fake_upgrade;
use sts2_core::monster::{attack, multi_attack};

pub struct Aeonglass;

/// `_additionalStrength`
const ADDITIONAL_STRENGTH: usize = 0;
/// `_witherUpgradeCount`
pub const WITHER_UPGRADE_COUNT: usize = 1;

const EBB_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 32, 26);
const EBB_BLOCK: i32 = 33;
const EYE_LASERS_DAMAGE: AscValue = AscValue::new(Ascension::DeadlyEnemies, 12, 11);
const EYE_LASERS_REPEAT: i32 = 2;
const INCREASING_INTENSITY_BASE_STRENGTH: AscValue = AscValue::new(Ascension::DeadlyEnemies, 4, 3);
const WITHER_AMOUNT: AscValue = AscValue::new(Ascension::DeadlyEnemies, 2, 1);

hooks! { impl Hooks<CreatureId> for Aeonglass {
    // DROPPED(AfterDeath): only updates a music parameter.

    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: CreatureId, card: CardUid, _by_player: bool) -> R {
        if cx.card(card).id != CardId::Wither {
            return Ok(());
        }
        // MatchWitherToUpgradeCount(wither)
        for _ in 0..cx.monster(me).state[WITHER_UPGRADE_COUNT] {
            wither_fake_upgrade(cx.g, card);
        }
        Ok(())
    }
}}

/// `StatusIntent(WitherAmount)` is an ascension value; the intent holds a plain count.
fn build(b: &mut GraphBuilder, wither_amount: i32) {
    let ebb = b.mv("EBB_MOVE", ebb_move, vec![Intent::SingleAttack(EBB_DAMAGE.into()), Intent::Defend]);
    let eye_lasers = b.mv("EYE_LASERS_MOVE", eye_lasers_move, vec![Intent::MultiAttack(EYE_LASERS_DAMAGE.into(), EYE_LASERS_REPEAT.into())]);
    let intensity = b.mv("INCREASING_INTENSITY_MOVE", increasing_intensity_move, vec![Intent::Status(wither_amount), Intent::Buff]);
    b.follow(ebb, eye_lasers);
    b.follow(eye_lasers, intensity);
    b.follow(intensity, ebb);
    b.initial(ebb);
}

impl MonsterBehavior for Aeonglass {
    fn graph(&self, g: &Game, _me: CreatureId) -> &'static MoveGraph {
        if g.has_ascension(Ascension::DeadlyEnemies) {
            graph!(|b| { build(b, 2) })
        } else {
            graph!(|b| { build(b, 1) })
        }
    }

    fn after_added_to_room(&self, cx: &mut Cx, me: CreatureId) -> R {
        for item in cx.opponents_of(me) {
            // (WitheringPresencePower)ModelDb.Power<WitheringPresencePower>().ToMutable(); power.Target = item
            let power = PowerCmd::new_instance(cx.g, PowerId::WitheringPresencePower, me);
            cx.power_mut(power).target = Some(item);
            PowerCmd::apply_instance(cx, power, me, Dec::from_i32(6), Some(me), None)?;
        }
        PowerCmd::apply(cx, PowerId::ArtifactPower, me, Dec::from_i32(3), Some(me), None)?;
        Ok(())
    }
}

fn ebb_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    attack(cx, me, cx.asc(EBB_DAMAGE))?;
    CreatureCmd::gain_block(cx, me, Dec::from_i32(EBB_BLOCK), ValueProp::MOVE, None)?;
    Ok(())
}

fn eye_lasers_move(cx: &mut Cx, me: CreatureId, _targets: &[CreatureId]) -> R {
    multi_attack(cx, me, cx.asc(EYE_LASERS_DAMAGE), EYE_LASERS_REPEAT)
}

fn increasing_intensity_move(cx: &mut Cx, me: CreatureId, targets: &[CreatureId]) -> R {
    for &target in targets {
        // target.Player?.PlayerCombatState == null
        if !cx.creature(target).is_player {
            continue;
        }
        // PlayerCombatState.AllCards
        let all_cards: Vec<CardUid> = ALL_PILES.iter().flat_map(|p| cx.combat().pile(*p).iter().copied()).collect();
        for all_card in all_cards {
            if cx.card(all_card).id == CardId::Wither {
                wither_fake_upgrade(cx.g, all_card);
            }
        }
    }
    cx.monster_mut(me).state[WITHER_UPGRADE_COUNT] += 1;
    CardPileCmd::add_to_combat_and_preview(cx, CardId::Wither, PileType::Discard, cx.asc(WITHER_AMOUNT), false, CardPilePosition::Bottom)?;
    // IncreasingIntensityTotalStrength
    let total = cx.asc(INCREASING_INTENSITY_BASE_STRENGTH) + cx.monster(me).state[ADDITIONAL_STRENGTH];
    PowerCmd::apply(cx, PowerId::StrengthPower, me, Dec::from_i32(total), Some(me), None)?;
    cx.monster_mut(me).state[ADDITIONAL_STRENGTH] += 1;
    Ok(())
}
