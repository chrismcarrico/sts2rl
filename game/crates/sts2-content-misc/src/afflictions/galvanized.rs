// PORT-STATUS: done
//! `Galvanized` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Galvanized.cs`
//
// Other overrides: IsStackable, HasExtraCardText
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Galvanized : AfflictionModel
// {
//     public override bool IsStackable => true;
//     public override bool HasExtraCardText => true;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Galvanized;

// The class has no behaviour of its own: `IsStackable`/`HasExtraCardText` are table-driven and the
// effect lives in the power that applies it.
impl Hooks<CardUid> for Galvanized {}

impl AfflictionBehavior for Galvanized {}
