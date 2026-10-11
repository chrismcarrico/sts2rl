// PORT-STATUS: stub
//! `Girya` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Girya.cs`
//
// Hooks overridden in C#: AfterRoomEntered, TryModifyRestSiteOptions
// Other overrides: Rarity, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Girya : RelicModel
// {
//     private int _timesLifted;
//     public const int maxLifts = 3;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => TimesLifted;
//     [SavedProperty]
//     public int TimesLifted
//     {
//         get
//         {
//             return _timesLifted;
//         }
//         set
//         {
//             AssertMutable();
//             _timesLifted = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (TimesLifted > 0 && room is CombatRoom)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, TimesLifted, Owner.Creature, null);
//         }
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (TimesLifted >= 3)
//         {
//             return false;
//         }
//         options.Add(new LiftRestSiteOption(player));
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Girya;

impl Hooks<RelicRef> for Girya {}

impl RelicBehavior for Girya {
    fn ported(&self) -> bool {
        false
    }
}
