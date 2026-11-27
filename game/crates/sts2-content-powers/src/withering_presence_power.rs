// PORT-STATUS: done
//! `WitheringPresencePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/WitheringPresencePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Type, StackType, DisplayAmount, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class WitheringPresencePower : PowerModel
// {
//     private const int _baseCardsLeft = 6;
//     private const string _cardsLeftKey = "CardsLeft";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["CardsLeft"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardsLeft", 6m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             Wither wither = (Wither)ModelDb.Card<Wither>().ToMutable();
//             if (Owner.Monster is Aeonglass aeonglass)
//             {
//                 aeonglass.MatchWitherToUpgradeCount(wither);
//             }
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.FromCard(wither));
//             list.AddRange(ModelDb.Card<Wither>().HoverTips);
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Target.Player)
//         {
//             DynamicVars["CardsLeft"].BaseValue--;
//             InvokeDisplayAmountChanged();
//             if (DynamicVars["CardsLeft"].IntValue <= 0)
//             {
//                 await Cmd.Wait(0.5f);
//                 await CardPileCmd.AddToCombatAndPreview<Wither>(cardPlay.Card.Owner.Creature, PileType.Hand, 1, null);
//                 Flash();
//                 DynamicVars["CardsLeft"].BaseValue = 6m;
//                 InvokeDisplayAmountChanged();
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WitheringPresencePower;

const BASE_CARDS_LEFT: i32 = 6;
/// `DynamicVars["CardsLeft"]` of this instance, as a delta from the canonical value (6).
const CARDS_LEFT_DELTA: usize = 0;

/// `DynamicVars["CardsLeft"].IntValue`
fn cards_left(g: &Game, me: PowerRef) -> i32 {
    g.power_var(PowerId::WitheringPresencePower, Var::CardsLeft).trunc_i32() + g.power(me).data[CARDS_LEFT_DELTA]
}

hooks! { impl Hooks<PowerRef> for WitheringPresencePower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner == Target.Player)` (`Target.Player` is null for a pet).
        let target = cx.power(me).target.expect("WitheringPresencePower.Target");
        let owner = cx.card(play.card).owner;
        if cx.player_of(target) == Some(owner) {
            cx.power_mut(me).data[CARDS_LEFT_DELTA] -= 1;
            if cards_left(cx.g, me) <= 0 {
                // `AddToCombatAndPreview<Wither>(cardPlay.Card.Owner.Creature, PileType.Hand, 1)`
                CardPileCmd::add_to_combat_and_preview(cx, owner, CardId::Wither, PileType::Hand, 1, false, CardPilePosition::Bottom)?;
                // DynamicVars["CardsLeft"].BaseValue = 6m
                let base = cx.power_var(PowerId::WitheringPresencePower, Var::CardsLeft).trunc_i32();
                cx.power_mut(me).data[CARDS_LEFT_DELTA] = BASE_CARDS_LEFT - base;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for WitheringPresencePower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        cards_left(g, me)
    }
}
