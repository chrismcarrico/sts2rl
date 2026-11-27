// PORT-STATUS: done
//! `KingsCourage` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/KingsCourage.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class KingsCourage : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(15));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, target.Player, this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct KingsCourage;

impl Hooks<PotionRef> for KingsCourage {}

impl PotionBehavior for KingsCourage {
    fn on_use(&self, cx: &mut Cx, me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        let target = target.expect("target");
        // MP: `ForgeCmd.Forge(..., target.Player, this)`: the player the potion is thrown at forges.
        let who = cx.player_of(target).expect("target.Player");
        let amount = Dec::from_i32(cx.potion_var(PotionId::KingsCourage, Var::Forge).trunc_i32());
        ForgeCmd::forge(cx, who, amount, Some(ModelRef::Potion(me)))?;
        Ok(())
    }
}
