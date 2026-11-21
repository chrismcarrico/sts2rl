// PORT-STATUS: done
//! `NinjaScroll` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/NinjaScroll.cs`
//
// Hooks overridden in C#: BeforeHandDraw
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class NinjaScroll : RelicModel
// {
//     private const string _shivKey = "Shivs";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Shivs", 3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Shiv>();
//     public override async Task BeforeHandDraw(Player player, PlayerChoiceContext choiceContext, ICombatState combatState)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await Shiv.CreateInHand(Owner, DynamicVars["Shivs"].IntValue, combatState);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NinjaScroll;

hooks! { impl Hooks<RelicRef> for NinjaScroll {
    fn before_hand_draw(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `player == Owner && Owner.PlayerCombatState.TurnNumber <= 1` (every player's turn
        // number is the combat's: the players take their turns together).
        if player == cx.owner(_me) && cx.combat().turn_number <= 1 {
            let count = cx.relic_var(RelicId::NinjaScroll, Var::Shivs).trunc_i32();
            shared::shiv::create_in_hand(cx, cx.owner(_me), count)?;
        }
        Ok(())
    }

}}

impl RelicBehavior for NinjaScroll {}
