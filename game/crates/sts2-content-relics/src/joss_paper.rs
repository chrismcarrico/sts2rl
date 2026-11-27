// PORT-STATUS: done
//! `JossPaper` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/JossPaper.cs`
//
// Hooks overridden in C#: AfterCardExhausted, AfterSideTurnEnd, AfterCombatEnd
// Other overrides: FlashSfx, Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class JossPaper : RelicModel
// {
//     private const string _exhaustAmountKey = "ExhaustAmount";
//     private bool _isActivating;
//     private int _cardsExhausted;
//     private int _etherealCount;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CardsExhausted;
//             }
//             return DynamicVars["ExhaustAmount"].IntValue;
//         }
//     }
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty(SerializationCondition.SaveIfNotTypeDefault)]
//     public int CardsExhausted
//     {
//         get
//         {
//             return _cardsExhausted;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsExhausted = value;
//             Status = (((decimal)_cardsExhausted == DynamicVars["ExhaustAmount"].BaseValue - 1m) ? RelicStatus.Active : RelicStatus.Normal);
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private int EtherealCount
//     {
//         get
//         {
//             return _etherealCount;
//         }
//         set
//         {
//             AssertMutable();
//             _etherealCount = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("ExhaustAmount", 5m),
//         new CardsVar(1)
//     });
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner == Owner)
//         {
//             if (causedByEthereal)
//             {
//                 EtherealCount++;
//                 return;
//             }
//             CardsExhausted++;
//             await DrawIfThresholdMet(choiceContext);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             CardsExhausted += EtherealCount;
//             EtherealCount = 0;
//             await DrawIfThresholdMet(choiceContext);
//         }
//     }
//     private async Task DrawIfThresholdMet(PlayerChoiceContext choiceContext)
//     {
//         if (!((decimal)CardsExhausted < DynamicVars["ExhaustAmount"].BaseValue))
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//             await CardPileCmd.Draw(choiceContext, (int)((decimal)CardsExhausted / DynamicVars["ExhaustAmount"].BaseValue), Owner);
//             CardsExhausted %= DynamicVars["ExhaustAmount"].IntValue;
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         EtherealCount = 0;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JossPaper;

/// `CardsExhausted` (`[SavedProperty]`)
const CARDS_EXHAUSTED: usize = 0;
/// `_etherealCount`
const ETHEREAL_COUNT: usize = 1;
// DROPPED: `_isActivating` / `DoActivateVisuals`: flash and counter animation only.

/// `DrawIfThresholdMet(choiceContext)`
fn draw_if_threshold_met(cx: &mut Cx, me: RelicRef) -> R {
    let exhaust_amount = cx.relic_var(RelicId::JossPaper, Var::ExhaustAmount);
    let cards_exhausted = Dec::from_i32(cx.relic(me).unwrap().state[CARDS_EXHAUSTED]);
    if !(cards_exhausted < exhaust_amount) {
        let count = (cards_exhausted / exhaust_amount).trunc_i32();
        CardPileCmd::draw(cx, cx.owner(me), Dec::from_i32(count), false)?;
        let r = cx.relic_mut(me).unwrap();
        r.state[CARDS_EXHAUSTED] %= exhaust_amount.trunc_i32();
    }
    Ok(())
}

hooks! { impl Hooks<RelicRef> for JossPaper {
    fn after_card_exhausted(&self, cx: &mut Cx, me: RelicRef, card: CardUid, caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner == Owner) { ... }`
        if cx.card(card).owner != cx.owner(me) {
            return Ok(());
        }
        if caused_by_ethereal {
            cx.relic_mut(me).unwrap().state[ETHEREAL_COUNT] += 1;
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[CARDS_EXHAUSTED] += 1;
        draw_if_threshold_met(cx, me)
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(me)) {
            let r = cx.relic_mut(me).unwrap();
            r.state[CARDS_EXHAUSTED] += r.state[ETHEREAL_COUNT];
            r.state[ETHEREAL_COUNT] = 0;
            draw_if_threshold_met(cx, me)?;
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[ETHEREAL_COUNT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for JossPaper {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[CARDS_EXHAUSTED])
    }
}
