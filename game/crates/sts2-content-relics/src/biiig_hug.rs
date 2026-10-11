// PORT-STATUS: stub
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

impl Hooks<RelicRef> for BiiigHug {}

impl RelicBehavior for BiiigHug {
    fn ported(&self) -> bool {
        false
    }
}
