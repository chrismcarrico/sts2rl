// PORT-STATUS: done
//! `EssenceOfDarkness` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/EssenceOfDarkness.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class EssenceOfDarkness : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<DarkOrb>()
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         int count = Owner.PlayerCombatState.OrbQueue.Capacity;
//         for (int i = 0; i < count; i++)
//         {
//             await OrbCmd.Channel<DarkOrb>(choiceContext, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EssenceOfDarkness;

impl Hooks<PotionRef> for EssenceOfDarkness {}

impl PotionBehavior for EssenceOfDarkness {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let count = cx.pc(cx.owner(_me)).orb_capacity;
        for _ in 0..count {
            OrbCmd::channel(cx, cx.owner(_me), OrbId::DarkOrb)?;
        }
        Ok(())
    }
}
