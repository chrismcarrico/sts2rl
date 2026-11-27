// PORT-STATUS: done
//! `ForgottenSoul` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ForgottenSoul.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ForgottenSoul : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(1m, ValueProp.Unpowered));
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool _)
//     {
//         if (card.Owner == Owner)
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

pub struct ForgottenSoul;

hooks! { impl Hooks<RelicRef> for ForgottenSoul {
    fn after_card_exhausted(&self, cx: &mut Cx, _me: RelicRef, card: CardUid, _caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner == Owner)`
        if cx.card(card).owner != cx.owner(_me) {
            return Ok(());
        }
        let enemies = cx.hittable_enemies();
        let creature = cx.rng(Stream::CombatTargets).next_item(&enemies);
        if let Some(creature) = creature {
            let damage = cx.relic_var(RelicId::ForgottenSoul, Var::Damage);
            CreatureCmd::damage_one(cx, creature, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for ForgottenSoul {}
