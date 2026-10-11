// PORT-STATUS: stub
//! `LanternKey` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/LanternKey.cs`
//
// Hooks overridden in C#: ModifyUnknownMapPointRoomTypes, ModifyNextEvent
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class LanternKey : CardModel
// {
//     private const int _gloryActIndex = 2;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public LanternKey()
//         : base(-1, CardType.Quest, CardRarity.Quest, TargetType.Self)
//     {
//     }
//     public override IReadOnlySet<RoomType> ModifyUnknownMapPointRoomTypes(IReadOnlySet<RoomType> roomTypes)
//     {
//         if (2 != Owner.RunState.CurrentActIndex)
//         {
//             return roomTypes;
//         }
//         return new HashSet<RoomType> { RoomType.Event };
//     }
//     public override EventModel ModifyNextEvent(EventModel currentEvent)
//     {
//         if (2 != Owner.RunState.CurrentActIndex)
//         {
//             return currentEvent;
//         }
//         return ModelDb.Event<WarHistorianRepy>();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LanternKey;

impl Hooks<CardUid> for LanternKey {}

impl CardBehavior for LanternKey {
    fn ported(&self) -> bool {
        false
    }
}
