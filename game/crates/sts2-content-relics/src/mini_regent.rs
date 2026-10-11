// PORT-STATUS: stub
//! `MiniRegent` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/MiniRegent.cs`
//
// Hooks overridden in C#: AfterStarsSpent, BeforeSideTurnStart, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class MiniRegent : RelicModel
// {
//     private bool _usedThisTurn;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private bool UsedThisTurn
//     {
//         get
//         {
//             return _usedThisTurn;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisTurn = value;
//         }
//     }
//     public override async Task AfterStarsSpent(int amount, Player spender)
//     {
//         if (spender == Owner && !UsedThisTurn)
//         {
//             UsedThisTurn = true;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         UsedThisTurn = false;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisTurn = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MiniRegent;

impl Hooks<RelicRef> for MiniRegent {}

impl RelicBehavior for MiniRegent {
    fn ported(&self) -> bool {
        false
    }
}
