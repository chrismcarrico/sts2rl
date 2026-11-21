// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for InfusedCore {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&cx.owner_creature(_me)) && cx.combat().turn_number <= 1 {
            let lightning = cx.relic_var(RelicId::InfusedCore, Var::Lightning);
            let mut i = 0;
            while Dec::from_i32(i) < lightning {
                OrbCmd::channel(cx, cx.owner(_me), OrbId::LightningOrb)?;
                i += 1;
            }
        }
        Ok(())
    }

    fn modify_orb_value(&self, g: &Game, _me: RelicRef, orb: &OrbInst, value: Dec) -> Dec {
        // MP: `if (orb.Owner != Owner) return value;`
        if g.owner(orb.uid) != g.owner(_me) {
            return value;
        }
        if orb.id != OrbId::LightningOrb {
            return value;
        }
        value + g.relic_var(RelicId::InfusedCore, Var::ExtraDamage)
    }
}}

impl RelicBehavior for InfusedCore {}
