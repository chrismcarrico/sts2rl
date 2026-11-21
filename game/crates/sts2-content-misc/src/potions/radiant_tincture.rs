// PORT-STATUS: done
//! `RadiantTincture` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/RadiantTincture.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class RadiantTincture : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new PowerVar<RadiancePower>(3m)
//     });
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, target.Player);
//         await PowerCmd.Apply<RadiancePower>(choiceContext, target, DynamicVars["RadiancePower"].BaseValue, Owner.Creature, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RadiantTincture;

impl Hooks<PotionRef> for RadiantTincture {}

impl PotionBehavior for RadiantTincture {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        let energy = cx.potion_var(PotionId::RadiantTincture, Var::Energy).trunc_i32();
        // MP: `target.Player` (an AnyPlayer potion can be thrown to a teammate).
        let tp = cx.player_of(target).expect("AnyPlayer potion target is a player");
        PlayerCmd::gain_energy(cx, tp, Dec::from_i32(energy))?;
        let amount = cx.potion_var(PotionId::RadiantTincture, Var::RadiancePower);
        PowerCmd::apply(cx, PowerId::RadiancePower, target, amount, Some(cx.owner_creature(_me)), None)?;
        Ok(())
    }
}
