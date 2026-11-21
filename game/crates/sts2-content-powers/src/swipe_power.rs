// PORT-STATUS: done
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
// `Steal(card)` is `sts2_core::shared::swipe::steal`.

hooks! { impl Hooks<PowerRef> for SwipePower {
    fn before_death(&self, cx: &mut Cx, me: PowerRef, target: CreatureId) -> R {
        if me.owner != target {
            return Ok(());
        }
        // StolenCard?.DeckVersion == null
        let Some(deck_version) = cx.power(me).card.and_then(|c| cx.card(c).deck_version) else { return Ok(()) };
        // runState.AddCard(StolenCard.DeckVersion, Target.Player): the deck version is still the
        // victim's card (`Steal` takes it from `card.Owner`'s deck), so it returns to that deck.
        cx.card_mut(deck_version).removed = false;
        // ((CombatRoom)runState.CurrentRoom).AddExtraReward(Target.Player, new SpecialCardReward(deckVersion, player))
        // MP: the reward goes to the robbed player (`Target.Player`, the stolen card's owner).
        let robbed = cx.power(me).target.and_then(|t| cx.player_of(t)).unwrap_or_else(|| cx.card(deck_version).owner);
        run::add_extra_reward_for(cx.g, robbed, Reward::SpecialCard { card: deck_version });
        // DROPPED: SetCustomDescriptionEncounterSource: reward text.
        // MP-OK: `MarkLootReturned` on `Target.Player.NetId`'s map-point history entry: run-history bookkeeping only.
        // MP-OK: `Steal`'s `MarkLootStolen` on `card.Owner.NetId`: run-history bookkeeping only (`shared::swipe::steal`).
        Ok(())
    }
}}

impl PowerBehavior for SwipePower {}
