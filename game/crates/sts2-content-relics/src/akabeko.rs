// PORT-STATUS: done
//! `Akabeko` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Akabeko.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Akabeko : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<VigorPower>(8m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VigorPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await PowerCmd.Apply<VigorPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["VigorPower"].IntValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Akabeko;

hooks! { impl Hooks<RelicRef> for Akabeko {
    fn after_side_turn_start(&self, cx: &mut Cx, _me: RelicRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        let owner = cx.owner_creature(_me);
        if participants.contains(&owner) && cx.combat().turn_number <= 1 {
            let amount = Dec::from_i32(cx.relic_var(RelicId::Akabeko, Var::VigorPower).trunc_i32());
            PowerCmd::apply(cx, PowerId::VigorPower, owner, amount, Some(owner), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for Akabeko {}
