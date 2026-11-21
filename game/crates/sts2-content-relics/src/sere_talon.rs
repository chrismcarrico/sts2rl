// PORT-STATUS: done
//! `SereTalon` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SereTalon.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SereTalon : RelicModel
// {
//     private const string _cursesKey = "Curses";
//     private const string _wishesKey = "Wishes";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Curses", 2m),
//         new DynamicVar("Wishes", 3m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Wish>();
//     public override async Task AfterObtained()
//     {
//         List<CardModel> availableCurses = (from c in ModelDb.CardPool<CurseCardPool>().GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint)
//             where c.CanBeGeneratedByModifiers
//             orderby c.Id
//             select c).ToList();
//         List<CardPileAddResult> curseResults = new List<CardPileAddResult>();
//         for (int i = 0; i < DynamicVars["Curses"].IntValue; i++)
//         {
//             CardModel cardModel = Owner.RunState.Rng.Niche.NextItem(availableCurses);
//             availableCurses.Remove(cardModel);
//             CardModel card = Owner.RunState.CreateCard(cardModel, Owner);
//             curseResults.Add(await CardPileCmd.Add(card, PileType.Deck));
//         }
//         CardCmd.PreviewCardPileAdd(curseResults, 2f);
//         await Cmd.Wait(0.75f);
//         List<CardPileAddResult> wishResults = new List<CardPileAddResult>();
//         for (int i = 0; i < DynamicVars["Wishes"].IntValue; i++)
//         {
//             CardModel card2 = Owner.RunState.CreateCard(ModelDb.Card<Wish>(), Owner);
//             wishResults.Add(await CardPileCmd.Add(card2, PileType.Deck));
//         }
//         CardCmd.PreviewCardPileAdd(wishResults, 2f);
//         await Cmd.Wait(0.75f);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_event_b::add_random_curses;

pub struct SereTalon;

impl Hooks<RelicRef> for SereTalon {}

impl RelicBehavior for SereTalon {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let curses = cx.relic_var(RelicId::SereTalon, Var::Curses).trunc_i32();
        add_random_curses(cx, cx.owner(_me), curses)?;
        for _ in 0..cx.relic_var(RelicId::SereTalon, Var::Wishes).trunc_i32() {
            let card2 = run::create_card(cx.g, cx.owner(_me), CardId::Wish);
            CardPileCmd::add_to(cx, card2, PileType::Deck)?;
        }
        Ok(())
    }
}
