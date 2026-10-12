//! `MadScience`'s instance fields, written by the `TinkerTime` event and read by the view layer.

/// `_tinkerTimeType` (`[SavedProperty] TinkerTimeType`): a `CardType` as its discriminant
/// (0 = `CardType.None`, the state of a card the `TinkerTime` event has not configured).
pub const TINKER_TIME_TYPE: usize = 0;
/// `_tinkerTimeRider` (`[SavedProperty] TinkerTimeRider`): a [`RiderEffect`] discriminant.
pub const TINKER_TIME_RIDER: usize = 1;

/// `TinkerTime.RiderEffect`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RiderEffect {
    None = 0,
    Sapping = 1,
    Violence = 2,
    Choking = 3,
    Energized = 4,
    Wisdom = 5,
    Chaos = 6,
    Expertise = 7,
    Curious = 8,
    Improvement = 9,
}
