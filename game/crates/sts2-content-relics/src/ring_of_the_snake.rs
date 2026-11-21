// PORT-STATUS: done
//! `RingOfTheSnake` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RingOfTheSnake.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RingOfTheSnake : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return count;
//         }
//         return count + DynamicVars.Cards.BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RingOfTheSnake;

hooks! { impl Hooks<RelicRef> for RingOfTheSnake {
    fn modify_hand_draw(&self, g: &Game, _me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return count;`
        if player != g.owner(_me) {
            return count;
        }
        if g.combat().turn_number > 1 {
            return count;
        }
        count + g.relic_var(RelicId::RingOfTheSnake, Var::Cards)
    }

}}

impl RelicBehavior for RingOfTheSnake {}
