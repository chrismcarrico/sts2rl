// PORT-STATUS: done
//! `WarHammer` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WarHammer.cs`
//
// Hooks overridden in C#: AfterCombatVictory
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WarHammer : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     public override Task AfterCombatVictory(CombatRoom room)
//     {
//         if (room.RoomType != RoomType.Elite)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WarHammer;

hooks! { impl Hooks<RelicRef> for WarHammer {
    fn after_combat_victory(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type != RoomType::Elite {
            return Ok(());
        }
        // MP: `Owner` is the relic holder, not the first player
        let mut list: Vec<CardUid> = cx.player(cx.owner(_me)).deck.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Niche);
        let n = cx.relic_var(RelicId::WarHammer, Var::Cards).trunc_i32().max(0) as usize;
        for item in list.into_iter().take(n) {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }
}}

impl RelicBehavior for WarHammer {}
