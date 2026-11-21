// PORT-STATUS: done
//! `NightmarePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NightmarePower.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Type, InstanceType, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NightmarePower : PowerModel
// {
//     private class Data
//     {
//         public CardModel? selectedCard;
//     }
//     private const string _cardKey = "Card";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Card"));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner.Player)
//         {
//             CardModel card = GetInternalData<Data>().selectedCard;
//             for (int i = 0; i < Amount; i++)
//             {
//                 CardModel card2 = card.CreateClone();
//                 await CardPileCmd.AddGeneratedCardToCombat(card2, PileType.Hand, Owner.Player);
//             }
//             await PowerCmd.Remove(this);
//         }
//     }
//     public void SetSelectedCard(CardModel card)
//     {
//         CardModel cardModel = card.CreateClone();
//         CardCmd.ClearAffliction(cardModel);
//         GetInternalData<Data>().selectedCard = cardModel;
//         ((StringVar)DynamicVars["Card"]).StringValue = cardModel.Title;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// `Data.selectedCard` lives in `PowerInst::card`. `SetSelectedCard(card)` is called by the
// `Nightmare` card, which stores `card.CreateClone()` (affliction cleared) in that slot.
// DROPPED: the `Card` StringVar (card title for hover text).

pub struct NightmarePower;

hooks! { impl Hooks<PowerRef> for NightmarePower {
    fn before_hand_draw(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let card = cx.power(me).card.expect("NightmarePower.selectedCard");
            let mut i = 0;
            while i < cx.power(me).amount {
                let card2 = card::create_clone(cx.g, card);
                CardPileCmd::add_generated_card_to_combat(cx, card2, PileType::Hand, true, CardPilePosition::Bottom)?;
                i += 1;
            }
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

}}

impl PowerBehavior for NightmarePower {}
