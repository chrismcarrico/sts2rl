// PORT-STATUS: stub
//! `BoneTea` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoneTea.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoneTea : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsLeft = 1;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => CombatsLeft <= 0;
//     public override bool ShowCounter => false;
//     public override int DisplayAmount => Math.Max(0, CombatsLeft);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", CombatsLeft));
//     [SavedProperty]
//     public int CombatsLeft
//     {
//         get
//         {
//             return _combatsLeft;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsLeft = value;
//             DynamicVars["Combats"].BaseValue = _combatsLeft;
//             InvokeDisplayAmountChanged();
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (IsUsedUp)
//         {
//             return Task.CompletedTask;
//         }
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (CardModel card in PileType.Hand.GetPile(Owner).Cards)
//         {
//             CardCmd.Upgrade(card);
//         }
//         CombatsLeft--;
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoneTea;

impl Hooks<RelicRef> for BoneTea {}

impl RelicBehavior for BoneTea {
    fn ported(&self) -> bool {
        false
    }
}
