// PORT-STATUS: done
//! `BagOfPreparation` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BagOfPreparation.cs`
//
// Hooks overridden in C#: ModifyHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BagOfPreparation : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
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

pub struct BagOfPreparation;

hooks! { impl Hooks<RelicRef> for BagOfPreparation {
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return count;
        }
        if g.combat().turn_number > 1 {
            return count;
        }
        count + g.relic_var(RelicId::BagOfPreparation, Var::Cards)
    }
}}

impl RelicBehavior for BagOfPreparation {}
