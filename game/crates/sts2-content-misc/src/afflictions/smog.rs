// PORT-STATUS: done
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

// The class has no behaviour of its own: `IsStackable`/`HasExtraCardText` are table-driven and the
// effect lives in the power that applies it.
impl Hooks<CardUid> for Smog {}

impl AfflictionBehavior for Smog {}
