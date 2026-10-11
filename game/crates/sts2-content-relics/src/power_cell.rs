// PORT-STATUS: stub
//! `PowerCell` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PowerCell.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PowerCell : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             IEnumerable<CardModel> cards = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => !c.EnergyCost.CostsX && c.EnergyCost.GetWithModifiers(CostModifiers.Local) == 0).ToList().StableShuffle(Owner.RunState.Rng.CombatCardSelection)
//                 .Take(DynamicVars.Cards.IntValue);
//             await CardPileCmd.Add(cards, PileType.Hand);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PowerCell;

impl Hooks<RelicRef> for PowerCell {}

impl RelicBehavior for PowerCell {
    fn ported(&self) -> bool {
        false
    }
}
