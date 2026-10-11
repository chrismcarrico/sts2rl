// PORT-STATUS: stub
//! `Bound` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Bound.cs`
//
// Other overrides: HasExtraCardText
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Bound : AfflictionModel
// {
//     public override bool HasExtraCardText => true;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bound;

impl Hooks<CardUid> for Bound {}

impl AfflictionBehavior for Bound {
    fn ported(&self) -> bool {
        false
    }
}
