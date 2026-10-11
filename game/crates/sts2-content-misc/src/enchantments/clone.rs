// PORT-STATUS: done
//! `Clone` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Clone.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Clone : EnchantmentModel
// {
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Clone;

// The class is empty: the enchantment is only a marker that other classes look for.
impl Hooks<CardUid> for Clone {}

impl EnchantmentBehavior for Clone {}
