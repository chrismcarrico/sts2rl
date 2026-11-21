// PORT-STATUS: done
//! `BoundPhylactery` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoundPhylactery.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterEnergyResetLate
// Other overrides: Rarity, SpawnsPets
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoundPhylactery : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     public override bool SpawnsPets => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     public override async Task BeforeCombatStart()
//     {
//         await SummonPet();
//     }
//     public override async Task AfterEnergyResetLate(Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber != 1)
//         {
//             await SummonPet();
//         }
//     }
//     private async Task SummonPet()
//     {
//         await OstyCmd.Summon(new ThrowingPlayerChoiceContext(), Owner, DynamicVars.Summon.BaseValue, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoundPhylactery;

/// `SummonPet`
fn summon_pet(cx: &mut Cx, me: RelicRef) -> R {
    let amount = cx.relic_var(RelicId::BoundPhylactery, Var::Summon);
    OstyCmd::summon(cx, cx.owner(me), amount, Some(ModelRef::Relic(me)))?;
    Ok(())
}

hooks! { impl Hooks<RelicRef> for BoundPhylactery {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        summon_pet(cx, me)
    }

    fn after_energy_reset_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner && Owner.PlayerCombatState.TurnNumber != 1)` (turns are shared)
        if player == cx.owner(me) && cx.combat().turn_number != 1 {
            summon_pet(cx, me)?;
        }
        Ok(())
    }
}}

// `SpawnsPets` only tells the combat room to reserve a pet node (presentation).
impl RelicBehavior for BoundPhylactery {}
