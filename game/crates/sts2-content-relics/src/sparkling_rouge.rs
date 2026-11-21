// PORT-STATUS: done
//! `SparklingRouge` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SparklingRouge.cs`
//
// Hooks overridden in C#: AfterBlockCleared
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SparklingRouge : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new PowerVar<DexterityPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     public override async Task AfterBlockCleared(Creature creature)
//     {
//         if (creature == Owner.Creature && Owner.PlayerCombatState.TurnNumber == 3)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SparklingRouge;

hooks! { impl Hooks<RelicRef> for SparklingRouge {
    fn after_block_cleared(&self, cx: &mut Cx, _me: RelicRef, creature: CreatureId) -> R {
        let owner = cx.owner_creature(_me);
        if creature == owner && cx.combat().turn_number == 3 {
            let strength = cx.relic_var(RelicId::SparklingRouge, Var::StrengthPower);
            PowerCmd::apply(cx, PowerId::StrengthPower, owner, strength, Some(owner), None)?;
            let dexterity = cx.relic_var(RelicId::SparklingRouge, Var::DexterityPower);
            PowerCmd::apply(cx, PowerId::DexterityPower, owner, dexterity, Some(owner), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for SparklingRouge {}
