// PORT-STATUS: stub
//! `FuneraryMask` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FuneraryMask.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FuneraryMask : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Soul>();
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             Flash();
//             for (int i = 0; (decimal)i < DynamicVars.Cards.BaseValue; i++)
//             {
//                 CardModel card = combatState.CreateCard(ModelDb.Card<Soul>(), Owner);
//                 CardCmd.PreviewCardPileAdd(await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Draw, Owner, CardPilePosition.Random));
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FuneraryMask;

impl Hooks<RelicRef> for FuneraryMask {}

impl RelicBehavior for FuneraryMask {
    fn ported(&self) -> bool {
        false
    }
}
