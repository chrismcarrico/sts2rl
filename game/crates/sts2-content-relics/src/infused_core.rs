// PORT-STATUS: stub
//! `InfusedCore` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/InfusedCore.cs`
//
// Hooks overridden in C#: AfterSideTurnStart, ModifyOrbValue
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class InfusedCore : RelicModel
// {
//     private const string _lightningKey = "Lightning";
//     private const string _extraDamageKey = "ExtraDamage";
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("Lightning", 3m),
//         new DynamicVar("ExtraDamage", 1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             for (int i = 0; (decimal)i < DynamicVars["Lightning"].BaseValue; i++)
//             {
//                 await OrbCmd.Channel<LightningOrb>(new BlockingPlayerChoiceContext(), Owner);
//             }
//         }
//     }
//     public override decimal ModifyOrbValue(OrbModel orb, decimal value)
//     {
//         if (orb.Owner != Owner)
//         {
//             return value;
//         }
//         if (!(orb is LightningOrb))
//         {
//             return value;
//         }
//         return value + DynamicVars["ExtraDamage"].BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfusedCore;

impl Hooks<RelicRef> for InfusedCore {}

impl RelicBehavior for InfusedCore {
    fn ported(&self) -> bool {
        false
    }
}
