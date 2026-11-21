// PORT-STATUS: done
//! `PaelsBlood` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PaelsBlood.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PaelsBlood : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PaelsBlood;

hooks! { impl Hooks<RelicRef> for PaelsBlood {
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return count;`
        if player != g.owner(me) {
            return count;
        }
        count + Dec::from_i32(g.relic_var(RelicId::PaelsBlood, Var::Cards).trunc_i32())
    }
}}

impl RelicBehavior for PaelsBlood {}
