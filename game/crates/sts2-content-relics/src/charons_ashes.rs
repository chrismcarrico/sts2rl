// PORT-STATUS: done
//! `CharonsAshes` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CharonsAshes.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CharonsAshes : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool _)
//     {
//         if (card.Owner == Owner)
//         {
//             Flash();
//             DamageVar damage = DynamicVars.Damage;
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, damage.BaseValue, damage.Props, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CharonsAshes;

hooks! { impl Hooks<RelicRef> for CharonsAshes {
    fn after_card_exhausted(&self, cx: &mut Cx, _me: RelicRef, card: CardUid, _caused_by_ethereal: bool) -> R {
        // MP: `if (card.Owner == Owner)`
        if cx.card(card).owner != cx.owner(_me) {
            return Ok(());
        }
        let damage = RelicId::CharonsAshes.def().vars.iter().find(|v| v.key == Var::Damage).expect("Damage");
        let targets = cx.hittable_enemies();
        CreatureCmd::damage(cx, &targets, damage.base, damage.props, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}}

impl RelicBehavior for CharonsAshes {}
