// PORT-STATUS: done
//! `DistilledChaos` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/DistilledChaos.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class DistilledChaos : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(3));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("a296a3"));
//         await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner, DynamicVars.Repeat.IntValue, CardPilePosition.Top, forceExhaust: false);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DistilledChaos;

impl Hooks<PotionRef> for DistilledChaos {}

impl PotionBehavior for DistilledChaos {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let count = cx.potion_var(PotionId::DistilledChaos, Var::Repeat).trunc_i32();
        CardPileCmd::auto_play_from_draw_pile(cx, cx.owner(_me), count, CardPilePosition::Top, false)
    }
}
