// PORT-STATUS: done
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

// The class has no behaviour of its own: `IsStackable`/`HasExtraCardText` are table-driven and the
// effect lives in the power that applies it.
impl Hooks<CardUid> for Entangled {}

impl AfflictionBehavior for Entangled {}
