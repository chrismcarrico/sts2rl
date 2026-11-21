// PORT-STATUS: done
//! `GalvanicPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/GalvanicPower.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCardEnteredCombat, AfterCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class GalvanicPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("AfflictionTitle", ModelDb.Affliction<Galvanized>().Title.GetFormattedText()));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Galvanized>(Amount);
//     public override async Task BeforeCombatStart()
//     {
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Power);
//             foreach (CardModel item2 in enumerable)
//             {
//                 await CardCmd.Afflict<Galvanized>(item2, Amount);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Affliction == null && card.Type == CardType.Power)
//         {
//             await CardCmd.Afflict<Galvanized>(card, Amount);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Affliction is Galvanized)
//         {
//             VfxCmd.PlayOnCreature(cardPlay.Card.Owner.Creature, "vfx/vfx_attack_lightning");
//             await CreatureCmd.Damage(choiceContext, cardPlay.Card.Owner.Creature, Amount, ValueProp.Unpowered | ValueProp.Move, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_powers_shared::has_affliction;

pub struct GalvanicPower;

hooks! { impl Hooks<PowerRef> for GalvanicPower {
    fn before_combat_start(&self, cx: &mut Cx, me: PowerRef) -> R {
        let allies: Vec<CreatureId> = cx.combat().allies.clone();
        for item in allies {
            // MP: `if (!item.IsPlayer) continue; item.Player.PlayerCombatState.AllCards`: each player's own cards.
            let Some(p) = cx.player_of(item) else { continue };
            // LAZY: `AllCards.Where(Type == Power)` is enumerated while afflicting; afflicting moves no card.
            for c in cx.g.combat_cards_of(p) {
                if cx.card(c).ty() != CardType::Power {
                    continue;
                }
                let amount = cx.power(me).amount;
                CardCmd::afflict(cx, AfflictionId::Galvanized, c, Dec::from_i32(amount))?;
            }
        }
        Ok(())
    }

    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        if cx.card(card).afflict.is_none() && cx.card(card).ty() == CardType::Power {
            let amount = cx.power(me).amount;
            CardCmd::afflict(cx, AfflictionId::Galvanized, card, Dec::from_i32(amount))?;
        }
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        if has_affliction(cx.g, play.card, AfflictionId::Galvanized) {
            let amount = cx.power(me).amount;
            // MP: `cardPlay.Card.Owner.Creature`
            let target = cx.owner_creature(play.card);
            CreatureCmd::damage_one(cx, target, Dec::from_i32(amount), ValueProp::UNPOWERED | ValueProp::MOVE, None, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for GalvanicPower {}
