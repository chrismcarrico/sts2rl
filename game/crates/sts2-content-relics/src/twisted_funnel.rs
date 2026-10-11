// PORT-STATUS: stub
//! `TwistedFunnel` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TwistedFunnel.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TwistedFunnel : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PoisonPower>(4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<PoisonPower>());
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature) || Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return;
//         }
//         Flash();
//         foreach (Creature hittableEnemy in Owner.Creature.CombatState.HittableEnemies)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NSmokePuffVfx.Create(hittableEnemy, NSmokePuffVfx.SmokePuffColor.Green));
//         }
//         await Cmd.CustomScaledWait(0.2f, 0.4f);
//         foreach (Creature hittableEnemy2 in Owner.Creature.CombatState.HittableEnemies)
//         {
//             await PowerCmd.Apply<PoisonPower>(choiceContext, hittableEnemy2, DynamicVars["PoisonPower"].IntValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TwistedFunnel;

impl Hooks<RelicRef> for TwistedFunnel {}

impl RelicBehavior for TwistedFunnel {
    fn ported(&self) -> bool {
        false
    }
}
