// PORT-STATUS: done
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

/// No behaviour of its own: the Wongo event hands it out as a keepsake.
pub struct WongoCustomerAppreciationBadge;

impl Hooks<RelicRef> for WongoCustomerAppreciationBadge {}

impl RelicBehavior for WongoCustomerAppreciationBadge {}
