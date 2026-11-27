// PORT-STATUS: done
//! `BiiigHug` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BiiigHug.cs`
//
// Hooks overridden in C#: AfterShuffle
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BiiigHug : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Soot>();
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     public override async Task AfterObtained()
//     {
//         List<CardModel> cards = (await CardSelectCmd.FromDeckForRemoval(prefs: new CardSelectorPrefs(CardSelectorPrefs.RemoveSelectionPrompt, DynamicVars.Cards.IntValue), player: Owner)).ToList();
//         await CardPileCmd.RemoveFromDeck(cards);
//     }
//     public override async Task AfterShuffle(PlayerChoiceContext choiceContext, Player shuffler)
//     {
//         if (shuffler == Owner)
//         {
//             CardModel soot = shuffler.Creature.CombatState.CreateCard<Soot>(Owner);
//             await CardPileCmd.AddGeneratedCardToCombat(soot, PileType.Draw, Owner, CardPilePosition.Random);
//             Flash();
//             CardCmd.Preview(soot, 0.75f);
//             await Cmd.Wait(1f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BiiigHug;

hooks! { impl Hooks<RelicRef> for BiiigHug {
    fn after_shuffle(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (shuffler == Owner)`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let soot = combat::create_card(cx.g, cx.owner(_me), CardId::Soot);
        CardPileCmd::add_generated_card_to_combat(cx, soot, PileType::Draw, true, CardPilePosition::Random)?;
        Ok(())
    }
}}

impl RelicBehavior for BiiigHug {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let count = cx.relic_var(RelicId::BiiigHug, Var::Cards).trunc_i32();
        let cards = CardSelectCmd::from_deck_for_removal(cx, cx.owner(_me), Prefs::remove(count), None)?;
        CardPileCmd::remove_from_deck(cx, &cards)?;
        Ok(())
    }
}
