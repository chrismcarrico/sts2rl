// PORT-STATUS: done
//! `StoneCracker` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/StoneCracker.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class StoneCracker : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             Flash();
//             List<CardModel> cards = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList().StableShuffle(Owner.RunState.Rng.CombatCardSelection)
//                 .Take(DynamicVars.Cards.IntValue)
//                 .ToList();
//             CardCmd.Upgrade(cards, CardPreviewStyle.HorizontalLayout);
//             CardCmd.Preview(cards);
//             await Cmd.CustomScaledWait(0.5f, 1f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StoneCracker;

hooks! { impl Hooks<RelicRef> for StoneCracker {
    fn after_room_entered(&self, cx: &mut Cx, _me: RelicRef, room: &RoomInfo) -> R {
        if room.is_combat {
            // MP: `PileType.Draw.GetPile(Owner)`
            let mut cards: Vec<CardUid> = cx.pc(cx.owner(_me)).draw.iter().copied().filter(|c| cx.card(*c).is_upgradable()).collect();
            CardPileCmd::stable_shuffle_cards(cx.g, &mut cards, Stream::CombatCardSelection);
            cards.truncate(cx.relic_var(RelicId::StoneCracker, Var::Cards).trunc_i32().max(0) as usize);
            CardCmd::upgrade_many(cx.g, &cards);
        }
        Ok(())
    }
}}

impl RelicBehavior for StoneCracker {}
