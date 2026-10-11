// PORT-STATUS: stub
//! `ToastyMittens` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ToastyMittens.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ToastyMittens : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust),
//         HoverTipFactory.FromPower<StrengthPower>()
//     });
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player != Owner.Creature.Player)
//         {
//             return;
//         }
//         Flash();
//         await CardPileCmd.ShuffleIfNecessary(choiceContext, Owner);
//         IReadOnlyList<CardModel> cards = PileType.Draw.GetPile(player).Cards;
//         CardModel cardModel = null;
//         if (Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             cardModel = cards.FirstOrDefault((CardModel c) => !c.Keywords.Contains(CardKeyword.Innate));
//         }
//         if (cardModel == null)
//         {
//             cardModel = cards.FirstOrDefault();
//         }
//         if (cardModel != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//         await PowerCmd.Apply<StrengthPower>(choiceContext, player.Creature, DynamicVars.Strength.BaseValue, player.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ToastyMittens;

impl Hooks<RelicRef> for ToastyMittens {}

impl RelicBehavior for ToastyMittens {
    fn ported(&self) -> bool {
        false
    }
}
