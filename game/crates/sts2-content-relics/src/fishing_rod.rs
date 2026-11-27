// PORT-STATUS: done
//! `FishingRod` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FishingRod.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity, DisplayAmount, ShowCounter
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FishingRod : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsSeen;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override int DisplayAmount => CombatsSeen % DynamicVars["Combats"].IntValue;
//     public override bool ShowCounter => true;
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", 3m));
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         if (room.Encounter.RoomType != RoomType.Monster)
//         {
//             return Task.CompletedTask;
//         }
//         CombatsSeen++;
//         if (CombatsSeen % DynamicVars["Combats"].IntValue == 0)
//         {
//             Flash();
//             IEnumerable<CardModel> items = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable);
//             CardModel cardModel = Owner.RunState.Rng.Niche.NextItem(items);
//             if (cardModel != null)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FishingRod;

/// `CombatsSeen` (`[SavedProperty]`)
pub const COMBATS_SEEN: usize = 0;

hooks! { impl Hooks<RelicRef> for FishingRod {
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        // `room.Encounter.RoomType`
        if room.room_type != RoomType::Monster {
            return Ok(());
        }
        cx.relic_mut(me).expect("relic").state[COMBATS_SEEN] += 1;
        let seen = cx.relic(me).expect("relic").state[COMBATS_SEEN];
        if seen % cx.relic_var(RelicId::FishingRod, Var::Combats).trunc_i32() == 0 {
            // MP: `Owner` is the relic holder, not the first player
            let items: Vec<CardUid> = cx.player(cx.owner(me)).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
            let card = cx.rng(Stream::Niche).next_item(&items);
            if let Some(card) = card {
                CardCmd::upgrade(cx.g, card);
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for FishingRod {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me)?.state[COMBATS_SEEN] % g.relic_var(RelicId::FishingRod, Var::Combats).trunc_i32())
    }
}
