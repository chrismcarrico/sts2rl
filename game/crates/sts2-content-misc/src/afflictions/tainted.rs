// PORT-STATUS: done
//! `Tainted` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Tainted.cs`
//
// Other overrides: IsStackable, HasExtraCardText, CanAfflictCardType
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Tainted : AfflictionModel
// {
//     public override bool IsStackable => true;
//     public override bool HasExtraCardText => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromPowerWithPowerHoverTips<TaintedPower>(Amount);
//     public override bool CanAfflictCardType(CardType cardType)
//     {
//         return cardType == CardType.Skill;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Tainted;

impl Hooks<CardUid> for Tainted {}

impl AfflictionBehavior for Tainted {
    fn can_afflict_card_type(&self, ty: CardType) -> bool {
        ty == CardType::Skill
    }
}
