// PORT-STATUS: done
//! `Ringing` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Ringing.cs`
//
// Other overrides: HasExtraCardText
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Ringing : AfflictionModel
// {
//     public override bool HasExtraCardText => true;
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Ringing;

// The class has no behaviour of its own: `IsStackable`/`HasExtraCardText` are table-driven and the
// effect lives in the power that applies it.
impl Hooks<CardUid> for Ringing {}

impl AfflictionBehavior for Ringing {}
