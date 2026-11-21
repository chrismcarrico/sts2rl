// PORT-STATUS: done
//! `ReptileTrinket` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/ReptileTrinket.cs`
//
// Hooks overridden in C#: AfterPotionUsed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class ReptileTrinket : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<StrengthPower>(3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterPotionUsed(PotionModel potion, Creature? target)
//     {
//         if (potion.Owner == Owner && CombatManager.Instance.IsInProgress)
//         {
//             Flash();
//             await PowerCmd.Apply<ReptileTrinketPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReptileTrinket;

hooks! { impl Hooks<RelicRef> for ReptileTrinket {
    fn after_potion_used(&self, cx: &mut Cx, _me: RelicRef, _potion: PotionRef, _potion_id: PotionId, _target: Option<CreatureId>) -> R {
        // MP: `if (potion.Owner == Owner && ...)`
        if cx.owner(_potion) == cx.owner(_me) && hook::in_progress(cx.g) {
            let amount = cx.relic_var(RelicId::ReptileTrinket, Var::StrengthPower);
            PowerCmd::apply(cx, PowerId::ReptileTrinketPower, cx.owner_creature(_me), amount, Some(cx.owner_creature(_me)), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for ReptileTrinket {}
