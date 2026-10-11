// PORT-STATUS: done
//! `FakeMerchantsRug` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeMerchantsRug.cs`
//
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeMerchantsRug : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeMerchantsRug;

// No behaviour: the class only declares its rarity.
impl Hooks<RelicRef> for FakeMerchantsRug {}

impl RelicBehavior for FakeMerchantsRug {}
