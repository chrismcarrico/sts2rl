// PORT-STATUS: done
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

// The class has no behaviour of its own: `IsStackable`/`HasExtraCardText` are table-driven and the
// effect lives in the power that applies it.
impl Hooks<CardUid> for Bound {}

impl AfflictionBehavior for Bound {}
