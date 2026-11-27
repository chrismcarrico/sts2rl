// PORT-STATUS: done
//! `PersonalHivePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PersonalHivePower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PersonalHivePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Dazed>());
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult _, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target == Owner && dealer != null && props.IsPoweredAttack())
//         {
//             if (dealer.Monster is Osty)
//             {
//                 dealer = dealer.PetOwner.Creature;
//             }
//             CardPileAddResult[] statusCards = new CardPileAddResult[Amount];
//             for (int i = 0; i < Amount; i++)
//             {
//                 CardModel card = CombatState.CreateCard<Dazed>(dealer.Player);
//                 CardPileAddResult[] array = statusCards;
//                 int num = i;
//                 array[num] = await CardPileCmd.AddGeneratedCardToCombat(card, PileType.Draw, null, CardPilePosition.Random);
//             }
//             CardCmd.PreviewCardPileAdd(statusCards);
//             await Cmd.Wait(0.5f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PersonalHivePower;

hooks! { impl Hooks<PowerRef> for PersonalHivePower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, _result: &DamageResult, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target == me.owner && dealer.is_some() && props.is_powered_attack() {
            // MP: `if (dealer.Monster is Osty) dealer = dealer.PetOwner.Creature;` then `dealer.Player`:
            // the Dazed go to the attacking player (Osty's owner for Osty).
            let mut dealer = dealer.expect("dealer");
            if cx.creature(dealer).monster_id() == Some(MonsterId::Osty) {
                dealer = cx.creature(dealer).pet_owner.expect("Osty has an owner").creature();
            }
            // `dealer.Player` (null for a monster or another pet, where C# would fail): the port
            // takes the dealer's controlling player, as the one-player port did.
            let Some(player) = cx.controller_of(dealer) else { return Ok(()) };
            let mut i = 0;
            while i < cx.power(me).amount {
                let card = combat::create_card(cx.g, player, CardId::Dazed);
                CardPileCmd::add_generated_card_to_combat(cx, card, PileType::Draw, false, CardPilePosition::Random)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for PersonalHivePower {}
