// PORT-STATUS: done
//! `RainbowRing` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RainbowRing.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RainbowRing : RelicModel
// {
//     private int _attacksPlayedThisTurn;
//     private int _skillsPlayedThisTurn;
//     private int _powersPlayedThisTurn;
//     private int _activationCountThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new PowerVar<DexterityPower>(1m)
//     });
//     private int AttacksPlayedThisTurn
//     {
//         get
//         {
//             return _attacksPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _attacksPlayedThisTurn = value;
//         }
//     }
//     private int SkillsPlayedThisTurn
//     {
//         get
//         {
//             return _skillsPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _skillsPlayedThisTurn = value;
//         }
//     }
//     private int PowersPlayedThisTurn
//     {
//         get
//         {
//             return _powersPlayedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _powersPlayedThisTurn = value;
//         }
//     }
//     private int ActivationCountThisTurn
//     {
//         get
//         {
//             return _activationCountThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _activationCountThisTurn = value;
//             Status = ((_activationCountThisTurn > 0) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         AttacksPlayedThisTurn = 0;
//         SkillsPlayedThisTurn = 0;
//         PowersPlayedThisTurn = 0;
//         ActivationCountThisTurn = 0;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && ActivationCountThisTurn < 1)
//         {
//             AttacksPlayedThisTurn += ((cardPlay.Card.Type == CardType.Attack) ? 1 : 0);
//             SkillsPlayedThisTurn += ((cardPlay.Card.Type == CardType.Skill) ? 1 : 0);
//             PowersPlayedThisTurn += ((cardPlay.Card.Type == CardType.Power) ? 1 : 0);
//             if (AttacksPlayedThisTurn > 0 && SkillsPlayedThisTurn > 0 && PowersPlayedThisTurn > 0)
//             {
//                 Flash();
//                 await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//                 await PowerCmd.Apply<DexterityPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, null);
//                 ActivationCountThisTurn++;
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         AttacksPlayedThisTurn = 0;
//         SkillsPlayedThisTurn = 0;
//         PowersPlayedThisTurn = 0;
//         ActivationCountThisTurn = 0;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RainbowRing;

/// `_attacksPlayedThisTurn`
const ATTACKS: usize = 0;
/// `_skillsPlayedThisTurn`
const SKILLS: usize = 1;
/// `_powersPlayedThisTurn`
const POWERS: usize = 2;
/// `_activationCountThisTurn`
const ACTIVATIONS: usize = 3;

fn reset(cx: &mut Cx, me: RelicRef) {
    let r = cx.relic_mut(me).unwrap();
    r.state[ATTACKS] = 0;
    r.state[SKILLS] = 0;
    r.state[POWERS] = 0;
    r.state[ACTIVATIONS] = 0;
}

hooks! { impl Hooks<RelicRef> for RainbowRing {
    fn before_side_turn_start(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        reset(cx, me);
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Owner && ...)`
        if cx.card(play.card).owner == cx.owner(me) && hook::in_progress(cx.g) && cx.relic(me).unwrap().state[ACTIVATIONS] < 1 {
            let ty = cx.card(play.card).ty();
            let r = cx.relic_mut(me).unwrap();
            r.state[ATTACKS] += if ty == CardType::Attack { 1 } else { 0 };
            r.state[SKILLS] += if ty == CardType::Skill { 1 } else { 0 };
            r.state[POWERS] += if ty == CardType::Power { 1 } else { 0 };
            if r.state[ATTACKS] > 0 && r.state[SKILLS] > 0 && r.state[POWERS] > 0 {
                let owner = cx.owner_creature(me);
                let strength = cx.relic_var(RelicId::RainbowRing, Var::StrengthPower);
                PowerCmd::apply(cx, PowerId::StrengthPower, owner, strength, Some(owner), None)?;
                let dexterity = cx.relic_var(RelicId::RainbowRing, Var::DexterityPower);
                PowerCmd::apply(cx, PowerId::DexterityPower, owner, dexterity, Some(owner), None)?;
                cx.relic_mut(me).unwrap().state[ACTIVATIONS] += 1;
            }
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        reset(cx, me);
        Ok(())
    }
}}

impl RelicBehavior for RainbowRing {}
