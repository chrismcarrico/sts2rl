// PORT-STATUS: stub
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

impl Hooks<RelicRef> for RainbowRing {}

impl RelicBehavior for RainbowRing {
    fn ported(&self) -> bool {
        false
    }
}
