// PORT-STATUS: done
//! `HexPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HexPower.cs`
//
// Hooks overridden in C#: TryModifyKeywordsInCombat, AfterCardEnteredCombat, AfterDeath
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HexPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Hexed>(Amount);
//     public override bool TryModifyKeywordsInCombat(CardModel card, ISet<CardKeyword> keywords)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return false;
//         }
//         if (!(card.Affliction is Hexed))
//         {
//             return false;
//         }
//         return keywords.Add(CardKeyword.Ethereal);
//     }
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (CardModel allCard in Owner.Player.PlayerCombatState.AllCards)
//         {
//             await Afflict(allCard);
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player)
//         {
//             await Afflict(card);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         foreach (CardModel allCard in Owner.Player.PlayerCombatState.AllCards)
//         {
//             if (allCard.Affliction is Hexed)
//             {
//                 CardCmd.ClearAffliction(allCard);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     private async Task Afflict(CardModel card)
//     {
//         if (card.Affliction == null)
//         {
//             await CardCmd.Afflict<Hexed>(card, Amount);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_powers_shared::{all_cards, clear_afflictions, has_affliction};

pub struct HexPower;

/// `Afflict(card)`
fn afflict(cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
    if cx.card(card).afflict.is_none() {
        let amount = cx.power(me).amount;
        CardCmd::afflict(cx, AfflictionId::Hexed, card, Dec::from_i32(amount))?;
    }
    Ok(())
}

hooks! { impl Hooks<PowerRef> for HexPower {
    fn try_modify_keywords_in_combat(&self, g: &Game, me: PowerRef, card: CardUid, keywords: Keywords) -> Keywords {
        // card.Owner != Owner.Player
        if !g.creature(me.owner).is_player {
            return keywords;
        }
        if !has_affliction(g, card, AfflictionId::Hexed) {
            return keywords;
        }
        keywords | Keywords::ETHEREAL
    }

    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        // card.Owner == Owner.Player
        if cx.creature(me.owner).is_player {
            afflict(cx, me, card)?;
        }
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && Some(creature) == cx.power(me).applier {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for HexPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // `Owner.Player.PlayerCombatState.AllCards` (throws in C# when the owner is not a player).
        if cx.creature(me.owner).is_player {
            for c in all_cards(cx.g) {
                afflict(cx, me, c)?;
            }
        }
        Ok(())
    }

    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        if cx.creature(old_owner).is_player {
            clear_afflictions(cx.g, AfflictionId::Hexed);
        }
        Ok(())
    }
}
