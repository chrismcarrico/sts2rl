// PORT-STATUS: done
//! `LostWisp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LostWisp.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LostWisp : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(8m, ValueProp.Unpowered));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && cardPlay.Card.Type == CardType.Power)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage.BaseValue, DynamicVars.Damage.Props, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LostWisp;

hooks! { impl Hooks<RelicRef> for LostWisp {
    fn after_card_played(&self, cx: &mut Cx, _me: RelicRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner && ...`
        if cx.card(play.card).owner == cx.owner(_me) && hook::in_progress(cx.g) && cx.card(play.card).ty() == CardType::Power {
            let targets = cx.hittable_enemies();
            let damage = cx.relic_var(RelicId::LostWisp, Var::Damage);
            CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for LostWisp {}
