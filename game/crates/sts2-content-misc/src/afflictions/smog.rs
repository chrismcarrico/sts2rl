// PORT-STATUS: stub
//! `Smog` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Smog.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Smog : AfflictionModel
// {
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Smog;

impl Hooks<CardUid> for Smog {}

impl AfflictionBehavior for Smog {
    fn ported(&self) -> bool {
        false
    }
}
