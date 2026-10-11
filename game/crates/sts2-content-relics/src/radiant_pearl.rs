// PORT-STATUS: stub
//! `RadiantPearl` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RadiantPearl.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RadiantPearl : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.ForEnergy(this));
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<Luminesce>());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             List<CardModel> list = new List<CardModel>();
//             for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//             {
//                 list.Add(Owner.Creature.CombatState.CreateCard<Luminesce>(Owner));
//             }
//             await CardPileCmd.AddGeneratedCardsToCombat(list, PileType.Hand, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RadiantPearl;

impl Hooks<RelicRef> for RadiantPearl {}

impl RelicBehavior for RadiantPearl {
    fn ported(&self) -> bool {
        false
    }
}
