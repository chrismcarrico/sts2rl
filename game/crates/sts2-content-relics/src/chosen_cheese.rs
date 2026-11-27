// PORT-STATUS: done
//! `ChosenCheese` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ChosenCheese.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ChosenCheese : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(1m));
//     public override async Task AfterCombatEnd(CombatRoom _)
//     {
//         Flash();
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ChosenCheese;

hooks! { impl Hooks<RelicRef> for ChosenCheese {
    fn after_combat_end(&self, cx: &mut Cx, _me: RelicRef, _room: &RoomInfo) -> R {
        let max_hp = cx.relic_var(RelicId::ChosenCheese, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), max_hp)
    }
}}

impl RelicBehavior for ChosenCheese {}
