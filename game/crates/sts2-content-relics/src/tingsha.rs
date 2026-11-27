// PORT-STATUS: done
//! `Tingsha` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Tingsha.cs`
//
// Hooks overridden in C#: AfterCardDiscarded
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Tingsha : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterCardDiscarded(PlayerChoiceContext choiceContext, CardModel card)
//     {
//         if (card.Owner == Owner && Owner.Creature.Side == Owner.Creature.CombatState.CurrentSide)
//         {
//             Flash();
//             Creature creature = Owner.RunState.Rng.CombatTargets.NextItem(Owner.Creature.CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 VfxCmd.PlayOnCreatureCenter(creature, "vfx/vfx_attack_blunt");
//                 await CreatureCmd.Damage(choiceContext, creature, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `DynamicVars.Damage.Props`
fn damage_props() -> ValueProp {
    RelicId::Tingsha.def().vars.iter().find(|v| v.key == Var::Damage).expect("Damage var").props
}

pub struct Tingsha;

hooks! { impl Hooks<RelicRef> for Tingsha {
    fn after_card_discarded(&self, cx: &mut Cx, _me: RelicRef, card: CardUid) -> R {
        let p = cx.owner_creature(_me);
        // MP: `card.Owner == Owner && Owner.Creature.Side == CurrentSide`
        if cx.card(card).owner == cx.owner(_me) && cx.creature(p).side == cx.combat().side {
            let enemies = cx.hittable_enemies();
            if let Some(creature) = cx.rng(Stream::CombatTargets).next_item(&enemies) {
                let damage = cx.relic_var(RelicId::Tingsha, Var::Damage);
                CreatureCmd::damage_one(cx, creature, damage, damage_props(), Some(p), None)?;
            }
        }
        Ok(())
    }

}}

impl RelicBehavior for Tingsha {}
