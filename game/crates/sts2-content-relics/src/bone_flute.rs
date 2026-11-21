// PORT-STATUS: done
//! `BoneFlute` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoneFlute.cs`
//
// Hooks overridden in C#: AfterAttack
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoneFlute : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(2m, ValueProp.Unpowered));
//     public override Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (!(command.Attacker?.Monster is Osty))
//         {
//             return Task.CompletedTask;
//         }
//         if (command.Attacker.PetOwner?.Creature != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `command.Attacker.PetOwner?.Creature` is `pet_owner_creature`.

pub struct BoneFlute;

hooks! { impl Hooks<RelicRef> for BoneFlute {
    fn after_attack(&self, cx: &mut Cx, _me: RelicRef, command: &mut DamageCmd::AttackCommand) -> R {
        // !(command.Attacker?.Monster is Osty)
        let Some(attacker) = command.attacker else { return Ok(()) };
        if cx.creature(attacker).monster_id() != Some(MonsterId::Osty) {
            return Ok(());
        }
        if cx.g.pet_owner_creature(attacker) != Some(cx.owner_creature(_me)) {
            return Ok(());
        }
        // `CreatureCmd.GainBlock(creature, DynamicVars.Block, null)`: `BlockVar(2m, ValueProp.Unpowered)`.
        let block = cx.relic_var(RelicId::BoneFlute, Var::Block);
        CreatureCmd::gain_block(cx, cx.owner_creature(_me), block, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
}}

impl RelicBehavior for BoneFlute {}
