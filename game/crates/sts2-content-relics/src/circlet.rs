// PORT-STATUS: done
//! `Circlet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Circlet.cs`
//
// Other overrides: Rarity, IsStackable
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Circlet : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.None;
//     public override bool IsStackable => true;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Circlet;

// No behaviour: `Rarity` and `IsStackable` are table-driven.
impl Hooks<RelicRef> for Circlet {}

impl RelicBehavior for Circlet {}
