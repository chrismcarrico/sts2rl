// PORT-STATUS: done
//! `Brimstone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Brimstone.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Brimstone : RelicModel
// {
//     private const string _selfStrengthKey = "SelfStrength";
//     private const string _enemyStrengthKey = "EnemyStrength";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>("SelfStrength", 2m),
//         new PowerVar<StrengthPower>("EnemyStrength", 1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["SelfStrength"].BaseValue, Owner.Creature, null);
//             IEnumerable<Creature> targets = from c in combatState.GetOpponentsOf(Owner.Creature)
//                 where c.IsAlive
//                 select c;
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), targets, DynamicVars["EnemyStrength"].BaseValue, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Brimstone;

hooks! { impl Hooks<RelicRef> for Brimstone {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.owner_creature(_me);
        if participants.contains(&owner) {
            let self_strength = cx.relic_var(RelicId::Brimstone, Var::SelfStrength);
            PowerCmd::apply(cx, PowerId::StrengthPower, owner, self_strength, Some(owner), None)?;
            let targets: Vec<CreatureId> = cx.opponents_of(owner).into_iter().filter(|c| cx.is_alive(*c)).collect();
            let enemy_strength = cx.relic_var(RelicId::Brimstone, Var::EnemyStrength);
            PowerCmd::apply_all(cx, PowerId::StrengthPower, &targets, enemy_strength, None, None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Brimstone {}
