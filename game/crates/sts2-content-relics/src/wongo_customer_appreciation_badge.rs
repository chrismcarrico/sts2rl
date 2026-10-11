// PORT-STATUS: stub
//! `WongoCustomerAppreciationBadge` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WongoCustomerAppreciationBadge.cs`
//
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WongoCustomerAppreciationBadge : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WongoCustomerAppreciationBadge;

impl Hooks<RelicRef> for WongoCustomerAppreciationBadge {}

impl RelicBehavior for WongoCustomerAppreciationBadge {
    fn ported(&self) -> bool {
        false
    }
}
