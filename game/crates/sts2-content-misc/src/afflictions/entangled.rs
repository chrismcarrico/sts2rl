// PORT-STATUS: stub
//! `Entangled` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Entangled.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Entangled : AfflictionModel
// {
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Entangled;

impl Hooks<CardUid> for Entangled {}

impl AfflictionBehavior for Entangled {
    fn ported(&self) -> bool {
        false
    }
}
