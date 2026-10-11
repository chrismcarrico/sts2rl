// PORT-STATUS: blocked
//! `SwipePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SwipePower.cs`
//
// Hooks overridden in C#: BeforeDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SwipePower : PowerModel
// {
//     private CardModel? _stolenCard;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public CardModel? StolenCard
//     {
//         get
//         {
//             return _stolenCard;
//         }
//         set
//         {
//             AssertMutable();
//             _stolenCard = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             if (StolenCard == null)
//             {
//                 return Array.Empty<IHoverTip>();
//             }
//             return new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard(StolenCard));
//         }
//     }
//     public override Task BeforeDeath(Creature target)
//     {
//         if (Owner != target)
//         {
//             return Task.CompletedTask;
//         }
//         if (StolenCard?.DeckVersion == null)
//         {
//             return Task.CompletedTask;
//         }
//         IRunState runState = CombatState.RunState;
//         runState.AddCard(StolenCard.DeckVersion, Target.Player);
//         SpecialCardReward specialCardReward = new SpecialCardReward(StolenCard.DeckVersion, Target.Player);
//         specialCardReward.SetCustomDescriptionEncounterSource(ModelDb.Encounter<ThievingHopperWeak>().Id);
//         ((CombatRoom)runState.CurrentRoom).AddExtraReward(Target.Player, specialCardReward);
//         runState.CurrentMapPointHistoryEntry?.GetEntry(Target.Player.NetId).MarkLootReturned();
//         return Task.CompletedTask;
//     }
//     public async Task Steal(CardModel card)
//     {
//         Target = card.Owner.Creature;
//         StolenCard = card;
//         if (card.DeckVersion != null)
//         {
//             await CardPileCmd.RemoveFromDeck(card.DeckVersion, showPreview: false);
//             card.Owner.RunState.CurrentMapPointHistoryEntry?.GetEntry(card.Owner.NetId).MarkLootStolen();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwipePower;

// `StolenCard` is `PowerInst::card`; `Target` is `PowerInst::target`.
//
// BLOCKED(core): swipe-steal. `SwipePower.Steal(card)` is a public method called by the stealing monster, so it
// has to live in `sts2_core::shared`. It sets `Target = card.Owner.Creature`, `StolenCard = card` and, when the
// card has a `DeckVersion`, calls `CardPileCmd.RemoveFromDeck(card.DeckVersion, showPreview: false)`.
// `CardPileCmd::remove_from_deck` frees the card's arena slot, while the C# keeps the removed deck card alive so
// that `BeforeDeath` can hand it back (`runState.AddCard` + `SpecialCardReward`).

hooks! { impl Hooks<PowerRef> for SwipePower {
    fn before_death(&self, cx: &mut Cx, me: PowerRef, target: CreatureId) -> R {
        if me.owner != target {
            return Ok(());
        }
        // StolenCard?.DeckVersion == null
        let Some(deck_version) = cx.power(me).card.and_then(|c| cx.card(c).deck_version) else { return Ok(()) };
        // BLOCKED(core): swipe-steal. Needs the deck card to still be allocated (see above).
        if !cx.card(deck_version).live {
            return Ok(());
        }
        // runState.AddCard(StolenCard.DeckVersion, Target.Player)
        cx.card_mut(deck_version).removed = false;
        // ((CombatRoom)runState.CurrentRoom).AddExtraReward(Target.Player, new SpecialCardReward(deckVersion, player))
        if cx.in_run() {
            cx.run_mut().extra_rewards.push(sts2_core::run::types::Reward::SpecialCard { card: deck_version });
        }
        // DROPPED: SetCustomDescriptionEncounterSource, MarkLootReturned: reward text and run-history bookkeeping.
        Ok(())
    }
}}

impl PowerBehavior for SwipePower {
    fn ported(&self) -> bool {
        false
    }
}
