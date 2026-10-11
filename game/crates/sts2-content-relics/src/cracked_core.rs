// PORT-STATUS: stub
//! `CrackedCore` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CrackedCore.cs`
//
// Hooks overridden in C#: BeforeSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CrackedCore : RelicModel
// {
//     private const string _lightningKey = "Lightning";
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Lightning", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public override async Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             for (int i = 0; (decimal)i < DynamicVars["Lightning"].BaseValue; i++)
//             {
//                 await OrbCmd.Channel<LightningOrb>(new BlockingPlayerChoiceContext(), Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrackedCore;

impl Hooks<RelicRef> for CrackedCore {}

impl RelicBehavior for CrackedCore {
    fn ported(&self) -> bool {
        false
    }
}
