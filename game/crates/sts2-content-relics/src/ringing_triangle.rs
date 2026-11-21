// PORT-STATUS: done
//! `RingingTriangle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RingingTriangle.cs`
//
// Hooks overridden in C#: ShouldFlush
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RingingTriangle : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Retain));
//     public override bool ShouldFlush(Player player)
//     {
//         if (player != Owner)
//         {
//             return true;
//         }
//         return Owner.PlayerCombatState.TurnNumber > 1;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RingingTriangle;

hooks! { impl Hooks<RelicRef> for RingingTriangle {
    fn should_flush(&self, g: &Game, me: RelicRef, player: PlayerId) -> bool {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return true;
        }
        g.combat().turn_number > 1
    }
}}

impl RelicBehavior for RingingTriangle {}
