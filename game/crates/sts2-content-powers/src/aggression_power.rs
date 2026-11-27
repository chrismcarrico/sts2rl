// PORT-STATUS: done
//! `AggressionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/AggressionPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class AggressionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return;
//         }
//         CardPile pile = PileType.Discard.GetPile(Owner.Player);
//         IEnumerable<CardModel> source = pile.Cards.Where((CardModel c) => c.Type == CardType.Attack);
//         IEnumerable<CardModel> enumerable = source.ToList().UnstableShuffle(Owner.Player.RunState.Rng.CombatCardSelection).Take(Amount);
//         foreach (CardModel card in enumerable)
//         {
//             await CardPileCmd.Add(card, PileType.Hand);
//             if (card.IsUpgradable)
//             {
//                 CardCmd.Upgrade(card);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AggressionPower;

hooks! { impl Hooks<PowerRef> for AggressionPower {
    fn before_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        // `source.ToList().UnstableShuffle(rng).Take(Amount)`: the snapshot and the shuffle are eager.
        let mut source: Vec<CardUid> = cx.pc(cx.owner(me)).discard.iter().copied().filter(|c| cx.card(*c).ty() == CardType::Attack).collect();
        cx.rng(Stream::CombatCardSelection).shuffle(&mut source);
        let amount = cx.power(me).amount.max(0) as usize;
        for card in source.into_iter().take(amount) {
            CardPileCmd::add_to(cx, card, PileType::Hand)?;
            if cx.card(card).is_upgradable() {
                CardCmd::upgrade(cx.g, card);
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for AggressionPower {}
