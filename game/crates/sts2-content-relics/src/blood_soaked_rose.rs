// PORT-STATUS: done
//! `BloodSoakedRose` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BloodSoakedRose.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BloodSoakedRose : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.Add(HoverTipFactory.ForEnergy(this));
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<Enthralled>());
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override async Task AfterObtained()
//     {
//         await CardPileCmd.AddCurseToDeck<Enthralled>(Owner);
//     }
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Energy.BaseValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BloodSoakedRose;

hooks! { impl Hooks<RelicRef> for BloodSoakedRose {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + g.relic_var(RelicId::BloodSoakedRose, Var::Energy)
    }
}}

impl RelicBehavior for BloodSoakedRose {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        CardPileCmd::add_curse_to_deck(cx, cx.owner(_me), CardId::Enthralled)?;
        Ok(())
    }
}
