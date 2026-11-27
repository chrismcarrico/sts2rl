// PORT-STATUS: done
//! `TrashToTreasurePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TrashToTreasurePower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TrashToTreasurePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (card.Type == CardType.Status && creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             for (int i = 0; i < Amount; i++)
//             {
//                 OrbModel orb = OrbModel.GetRandomOrb(Owner.Player.RunState.Rng.CombatOrbGeneration).ToMutable();
//                 await OrbCmd.Channel(new ThrowingPlayerChoiceContext(), orb, Owner.Player);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `creator.Creature == Owner` through the hook's creator.

pub struct TrashToTreasurePower;

hooks! { impl Hooks<PowerRef> for TrashToTreasurePower {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid, creator: Option<PlayerId>) -> R {
        // creator != null && creator.Creature == Owner
        if let Some(owner) = creator.filter(|p| cx.card(card).ty() == CardType::Status && p.creature() == me.owner) {
            // MP: channels for `Owner.Player` (the creator), not the card's owner.
            let mut i = 0;
            while i < cx.power(me).amount {
                let orb = OrbCmd::get_random_orb(cx.rng(Stream::CombatOrbs));
                OrbCmd::channel(cx, owner, orb)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for TrashToTreasurePower {}
