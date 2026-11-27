// PORT-STATUS: done
//! `ScreamingFlagon` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ScreamingFlagon.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ScreamingFlagon : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(20m, ValueProp.Unpowered));
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature) && PileType.Hand.GetPile(Owner).IsEmpty)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ScreamingFlagon;

hooks! { impl Hooks<RelicRef> for ScreamingFlagon {
    fn before_side_turn_end(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        // MP: `PileType.Hand.GetPile(Owner)`
        if participants.contains(&cx.owner_creature(_me)) && cx.pc(cx.owner(_me)).hand.is_empty() {
            let targets = cx.hittable_enemies();
            let damage = cx.relic_var(RelicId::ScreamingFlagon, Var::Damage);
            CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for ScreamingFlagon {}
