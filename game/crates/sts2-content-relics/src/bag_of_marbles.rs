// PORT-STATUS: done
//! `BagOfMarbles` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BagOfMarbles.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BagOfMarbles : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<VulnerablePower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, combatState.HittableEnemies, DynamicVars.Vulnerable.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BagOfMarbles;

hooks! { impl Hooks<RelicRef> for BagOfMarbles {
    fn before_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.owner_creature(_me);
        if participants.contains(&owner) && cx.combat().turn_number <= 1 {
            let targets = cx.hittable_enemies();
            let amount = cx.relic_var(RelicId::BagOfMarbles, Var::VulnerablePower);
            PowerCmd::apply_all(cx, PowerId::VulnerablePower, &targets, amount, Some(owner), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for BagOfMarbles {}
