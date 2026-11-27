// PORT-STATUS: done
//! `TagTeamPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TagTeamPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayCount, AfterModifyingCardPlayCount
// Other overrides: Type, StackType, InstanceType, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TagTeamPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public override int DisplayAmount => 1;
//     public override int ModifyCardPlayCount(CardModel card, Creature? target, int playCount)
//     {
//         if (card.Type != CardType.Attack)
//         {
//             return playCount;
//         }
//         if (card.Owner.Creature == Applier)
//         {
//             return playCount;
//         }
//         if (card.TargetType == TargetType.AnyEnemy && target != Owner)
//         {
//             return playCount;
//         }
//         TargetType targetType = card.TargetType;
//         if ((uint)(targetType - 2) > 1u)
//         {
//             return playCount;
//         }
//         return playCount + Amount;
//     }
//     public override async Task AfterModifyingCardPlayCount(CardModel card)
//     {
//         await PowerCmd.Remove(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TagTeamPower;

// Only applied by the multiplayer-only `TagTeam`; ported literally.
hooks! { impl Hooks<PowerRef> for TagTeamPower {
    fn modify_card_play_count(&self, g: &Game, me: PowerRef, card: CardUid, target: Option<CreatureId>, play_count: i32) -> i32 {
        if g.card(card).ty() != CardType::Attack {
            return play_count;
        }
        // `card.Owner.Creature == Applier`
        if Some(g.owner_creature(card)) == g.power(me).applier {
            return play_count;
        }
        let target_type = card::target_type(g, card);
        if target_type == TargetType::AnyEnemy && target != Some(me.owner) {
            return play_count;
        }
        // `(uint)(targetType - 2) > 1u`: neither AnyEnemy nor AllEnemies.
        if !matches!(target_type, TargetType::AnyEnemy | TargetType::AllEnemies) {
            return play_count;
        }
        play_count + g.power(me).amount
    }
    fn after_modifying_card_play_count(&self, cx: &mut Cx, me: PowerRef, _card: CardUid) -> R {
        PowerCmd::remove(cx, me)
    }
}}

impl PowerBehavior for TagTeamPower {
    fn display_amount(&self, _g: &Game, _me: PowerRef) -> i32 {
        1
    }
}
