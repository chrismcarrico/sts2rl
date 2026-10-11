// PORT-STATUS: stub
//! `PotOfGhouls` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PotOfGhouls.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PotOfGhouls : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Soul>());
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         await Soul.CreateInHand(Owner, DynamicVars.Cards.IntValue, Owner.Creature.CombatState);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PotOfGhouls;

impl Hooks<PotionRef> for PotOfGhouls {}

impl PotionBehavior for PotOfGhouls {
    fn ported(&self) -> bool {
        false
    }
}
