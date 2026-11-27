// PORT-STATUS: done
//! `BurningBlood` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BurningBlood.cs`
//
// Hooks overridden in C#: AfterCombatVictory
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BurningBlood : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(6m));
//     public override async Task AfterCombatVictory(CombatRoom _)
//     {
//         if (!Owner.Creature.IsDead)
//         {
//             Flash();
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BurningBlood;

hooks! { impl Hooks<RelicRef> for BurningBlood {
    fn after_combat_victory(&self, cx: &mut Cx, _me: RelicRef, _room: &RoomInfo) -> R {
        if !cx.is_dead(cx.owner_creature(_me)) {
            let heal = cx.relic_var(RelicId::BurningBlood, Var::Heal);
            CreatureCmd::heal(cx, cx.owner_creature(_me), heal)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BurningBlood {}
