// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for PowerCell {
    fn before_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let mut cards: Vec<CardUid> = cx
                .pc(cx.owner(_me))
                .draw
                .iter()
                .copied()
                .filter(|&c| !cx.card(c).cost.costs_x && card::cost_with_modifiers(cx.g, c, true, false) == 0)
                .collect();
            CardPileCmd::stable_shuffle_cards(cx.g, &mut cards, Stream::CombatCardSelection);
            cards.truncate(cx.relic_var(RelicId::PowerCell, Var::Cards).trunc_i32().max(0) as usize);
            CardPileCmd::add_many(cx, &cards, PileType::Hand, CardPilePosition::Bottom, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for PowerCell {}
