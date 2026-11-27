// PORT-STATUS: done
//! `RedMask` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RedMask.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RedMask : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<WeakPower>(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<WeakPower>());
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await PowerCmd.Apply<WeakPower>(choiceContext, combatState.HittableEnemies, DynamicVars["WeakPower"].BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RedMask;

hooks! { impl Hooks<RelicRef> for RedMask {
    fn before_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.owner_creature(_me);
        if participants.contains(&owner) && cx.combat().turn_number <= 1 {
            let targets = cx.hittable_enemies();
            let amount = cx.relic_var(RelicId::RedMask, Var::WeakPower);
            PowerCmd::apply_all(cx, PowerId::WeakPower, &targets, amount, Some(owner), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RedMask {}
