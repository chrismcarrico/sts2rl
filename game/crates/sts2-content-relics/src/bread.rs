// PORT-STATUS: done
//! `Bread` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Bread.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Bread : RelicModel
// {
//     private const string _gainEnergyKey = "GainEnergy";
//     private const string _loseEnergyKey = "LoseEnergy";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar("GainEnergy", 1),
//         new EnergyVar("LoseEnergy", 2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         PlayerCombatState? playerCombatState = Owner.PlayerCombatState;
//         if (playerCombatState != null && playerCombatState.TurnNumber == 1)
//         {
//             return amount;
//         }
//         return amount + DynamicVars["GainEnergy"].BaseValue;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             await PlayerCmd.LoseEnergy(DynamicVars["LoseEnergy"].BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bread;

hooks! { impl Hooks<RelicRef> for Bread {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return amount;
        }
        // `Owner.PlayerCombatState` is null outside combat.
        if g.combat.as_deref().is_some_and(|c| c.turn_number == 1) {
            return amount;
        }
        amount + g.relic_var(RelicId::Bread, Var::GainEnergy)
    }

    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number == 1 {
            let lose = cx.relic_var(RelicId::Bread, Var::LoseEnergy);
            PlayerCmd::lose_energy(cx, cx.owner(_me), lose)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Bread {}
