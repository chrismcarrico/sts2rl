// PORT-STATUS: stub
//! `RedSkull` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RedSkull.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCombatEnd, AfterCurrentHpChanged
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RedSkull : RelicModel
// {
//     private const string _hpThresholdKey = "HpThreshold";
//     private bool _strengthApplied;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("HpThreshold", 50m),
//         new PowerVar<StrengthPower>(3m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private bool StrengthApplied
//     {
//         get
//         {
//             return _strengthApplied;
//         }
//         set
//         {
//             AssertMutable();
//             _strengthApplied = value;
//         }
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             await ModifyStrengthIfNecessary();
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         StrengthApplied = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCurrentHpChanged(Creature creature, decimal _)
//     {
//         if (CombatManager.Instance.IsInProgress)
//         {
//             await ModifyStrengthIfNecessary();
//         }
//     }
//     private async Task ModifyStrengthIfNecessary()
//     {
//         Creature creature = Owner.Creature;
//         bool flag = (decimal)creature.CurrentHp > (decimal)creature.MaxHp * (DynamicVars["HpThreshold"].BaseValue / 100m);
//         Status = ((!flag) ? RelicStatus.Active : RelicStatus.Normal);
//         decimal baseValue = DynamicVars.Strength.BaseValue;
//         if (flag && StrengthApplied)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, -baseValue, creature, null);
//             StrengthApplied = false;
//         }
//         else if (!flag && !StrengthApplied)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, baseValue, creature, null);
//             StrengthApplied = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RedSkull;

impl Hooks<RelicRef> for RedSkull {}

impl RelicBehavior for RedSkull {
    fn ported(&self) -> bool {
        false
    }
}
