// PORT-STATUS: stub
//! `EmberTea` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/EmberTea.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class EmberTea : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsLeft = 5;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => CombatsLeft <= 0;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => Math.Max(0, CombatsLeft);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Combats", CombatsLeft),
//         new PowerVar<StrengthPower>(2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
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
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!IsUsedUp && room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, null, null);
//             CombatsLeft--;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EmberTea;

impl Hooks<RelicRef> for EmberTea {}

impl RelicBehavior for EmberTea {
    fn ported(&self) -> bool {
        false
    }
}
