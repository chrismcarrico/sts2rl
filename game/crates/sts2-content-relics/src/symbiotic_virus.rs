// PORT-STATUS: done
//! `SymbioticVirus` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SymbioticVirus.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SymbioticVirus : RelicModel
// {
//     private const string _darknessKey = "Dark";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Dark", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<DarkOrb>()
//     });
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             for (int i = 0; (decimal)i < DynamicVars["Dark"].BaseValue; i++)
//             {
//                 await OrbCmd.Channel<DarkOrb>(new BlockingPlayerChoiceContext(), Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SymbioticVirus;

hooks! { impl Hooks<RelicRef> for SymbioticVirus {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let mut i = 0;
            while Dec::from_i32(i) < cx.relic_var(RelicId::SymbioticVirus, Var::Dark) {
                OrbCmd::channel(cx, cx.owner(_me), OrbId::DarkOrb)?;
                i += 1;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for SymbioticVirus {}
