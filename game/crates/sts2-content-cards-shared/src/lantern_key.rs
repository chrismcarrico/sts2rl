// PORT-STATUS: done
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

/// `_gloryActIndex`
const GLORY_ACT_INDEX: i32 = 2;

hooks! { impl Hooks<CardUid> for LanternKey {
    fn modify_unknown_map_point_room_types(&self, g: &Game, _me: CardUid, types: Vec<RoomType>) -> Vec<RoomType> {
        if GLORY_ACT_INDEX != g.act_index {
            return types;
        }
        vec![RoomType::Event]
    }
    fn modify_next_event(&self, g: &Game, _me: CardUid, event: EventId) -> EventId {
        if GLORY_ACT_INDEX != g.act_index {
            return event;
        }
        EventId::WarHistorianRepy
    }
}}

impl CardBehavior for LanternKey {}
