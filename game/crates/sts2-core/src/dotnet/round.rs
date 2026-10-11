//! Rounding helpers matching .NET.

/// `Math.Round(double)`: round half to even.
pub fn round_half_even(x: f64) -> f64 {
    libm::rint(x)
}

/// `MathF.Round(float)`: round half to even.
pub fn round_half_even_f32(x: f32) -> f32 {
    libm::rintf(x)
}

/// C# `(int)double` for in-range values: truncation toward zero.
pub fn trunc_i32(x: f64) -> i32 {
    x as i32
}
