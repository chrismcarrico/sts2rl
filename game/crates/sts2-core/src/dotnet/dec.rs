//! `System.Decimal` stand-in. Combat math in the game is done in `decimal` and only
//! truncated with `(int)` at commit points, so `Dec` exposes truncation as its only
//! lossy integer conversion.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Rem, Sub, SubAssign};

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default)]
pub struct Dec(Decimal);

// Stored as the 16-byte .NET-style layout so it works with non-self-describing formats.
impl Serialize for Dec {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        u128::from_le_bytes(self.0.serialize()).serialize(s)
    }
}
impl<'de> Deserialize<'de> for Dec {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Dec(Decimal::deserialize(u128::deserialize(d)?.to_le_bytes())))
    }
}

/// Decimal literal: `dec!(1.5)`, `dec!(-0.75)`, `dec!(8)`.
#[macro_export]
macro_rules! dec {
    (- $lit:literal) => {
        const { $crate::dotnet::Dec::parse_const(stringify!($lit), true) }
    };
    ($lit:literal) => {
        const { $crate::dotnet::Dec::parse_const(stringify!($lit), false) }
    };
}

impl Dec {
    pub const ZERO: Dec = Dec(Decimal::ZERO);
    pub const ONE: Dec = Dec(Decimal::ONE);

    /// Parses a plain decimal literal (digits, optional `.`, optional `m`/`_` separators) at compile time.
    pub const fn parse_const(s: &str, negative: bool) -> Dec {
        let b = s.as_bytes();
        let mut mant: u128 = 0;
        let mut scale: u32 = 0;
        let mut seen_dot = false;
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if c >= b'0' && c <= b'9' {
                mant = mant * 10 + (c - b'0') as u128;
                if seen_dot {
                    scale += 1;
                }
            } else if c == b'.' {
                assert!(!seen_dot, "bad decimal literal");
                seen_dot = true;
            } else if c == b'_' || c == b'm' {
            } else {
                panic!("bad decimal literal");
            }
            i += 1;
        }
        assert!(mant >> 96 == 0 && scale <= 28, "decimal literal out of range");
        Dec(Decimal::from_parts(
            mant as u32,
            (mant >> 32) as u32,
            (mant >> 64) as u32,
            negative && mant != 0,
            scale,
        ))
    }

    #[inline]
    pub fn from_i32(v: i32) -> Dec {
        Dec(Decimal::from(v))
    }

    #[inline]
    pub fn from_i64(v: i64) -> Dec {
        Dec(Decimal::from(v))
    }

    /// C# `(int)decimal`: truncation toward zero.
    #[inline]
    pub fn trunc_i32(self) -> i32 {
        self.0.trunc().to_i32().expect("decimal out of i32 range")
    }

    /// `Math.Floor(decimal)`
    pub fn floor(self) -> Dec {
        Dec(self.0.floor())
    }

    /// `Math.Ceiling(decimal)`
    pub fn ceil(self) -> Dec {
        Dec(self.0.ceil())
    }

    /// `Math.Round(decimal)`: half to even.
    pub fn round(self) -> Dec {
        Dec(self.0.round_dp_with_strategy(0, rust_decimal::RoundingStrategy::MidpointNearestEven))
    }

    pub fn abs(self) -> Dec {
        Dec(self.0.abs())
    }

    pub fn max(self, o: Dec) -> Dec {
        if self >= o {
            self
        } else {
            o
        }
    }

    pub fn min(self, o: Dec) -> Dec {
        if self <= o {
            self
        } else {
            o
        }
    }

    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// C# `(float)decimal` (`VarR4FromDec`): via double.
    pub fn to_f32(self) -> f32 {
        self.to_f64() as f32
    }

    /// C# `(double)decimal` (`VarR8FromDec`): `(low64 + high * 2^64) / 10^scale` in double arithmetic.
    pub fn to_f64(self) -> f64 {
        const POW10: [f64; 29] = [
            1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
            1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28,
        ];
        let m = self.0.mantissa().unsigned_abs();
        let low64 = m as u64;
        let high = (m >> 64) as u32;
        let dbl = (low64 as f64 + high as f64 * 18446744073709551616.0) / POW10[self.0.scale() as usize];
        if self.0.is_sign_negative() {
            -dbl
        } else {
            dbl
        }
    }

    /// C# `(decimal)float` (`VarDecFromR4`): rounds to 7 significant digits, half to even.
    pub fn from_f32(input: f32) -> Dec {
        const POW10: [f64; 29] = [
            1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
            1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28,
        ];
        let biased = ((input.to_bits() >> 23) & 0xFF) as i32;
        let exp = biased - 126;
        if exp < -94 {
            return Dec::ZERO;
        }
        assert!(exp <= 96, "float too large for decimal");
        let neg = input < 0.0;
        let mut dbl = input.abs() as f64;
        let mut power = 6 - ((exp * 19728) >> 16);
        if power >= 0 {
            if power > 28 {
                power = 28;
            }
            dbl *= POW10[power as usize];
        } else if power != -1 || dbl >= 1e7 {
            dbl /= POW10[(-power) as usize];
        } else {
            power = 0;
        }
        if dbl < 1e6 && power < 28 {
            dbl *= 10.0;
            power += 1;
        }
        let mant = libm::rint(dbl) as i64;
        if mant == 0 {
            return Dec::ZERO;
        }
        let mut d = if power < 0 {
            let mut v = Decimal::from(mant);
            for _ in 0..(-power) {
                v *= Decimal::TEN;
            }
            v
        } else {
            Decimal::new(mant, power as u32)
        };
        if neg {
            d = -d;
        }
        Dec(d.normalize())
    }

    /// C# `(decimal)double` (`VarDecFromR8`): rounds to 15 significant digits, half to even.
    pub fn from_f64(input: f64) -> Dec {
        const POW10: [f64; 29] = [
            1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
            1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28,
        ];
        let biased = ((input.to_bits() >> 52) & 0x7FF) as i32;
        let exp = biased - 1022;
        if exp < -94 {
            return Dec::ZERO;
        }
        assert!(exp <= 96, "double too large for decimal");
        let neg = input < 0.0;
        let mut dbl = input.abs();
        let mut power = 14 - ((exp * 19728) >> 16);
        if power >= 0 {
            if power > 28 {
                power = 28;
            }
            dbl *= POW10[power as usize];
        } else if power != -1 || dbl >= 1e15 {
            dbl /= POW10[(-power) as usize];
        } else {
            power = 0;
        }
        if dbl < 1e14 && power < 28 {
            dbl *= 10.0;
            power += 1;
        }
        let mant = libm::rint(dbl) as i64;
        if mant == 0 {
            return Dec::ZERO;
        }
        let mut d = if power < 0 {
            let mut v = Decimal::from(mant);
            for _ in 0..(-power) {
                v *= Decimal::TEN;
            }
            v
        } else {
            Decimal::new(mant, power as u32)
        };
        if neg {
            d = -d;
        }
        Dec(d.normalize())
    }

    pub fn inner(self) -> Decimal {
        self.0
    }
}

impl From<i32> for Dec {
    #[inline]
    fn from(v: i32) -> Dec {
        Dec::from_i32(v)
    }
}

impl PartialEq for Dec {
    #[inline]
    fn eq(&self, o: &Dec) -> bool {
        self.0 == o.0
    }
}
impl Eq for Dec {}
impl PartialOrd for Dec {
    #[inline]
    fn partial_cmp(&self, o: &Dec) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Dec {
    #[inline]
    fn cmp(&self, o: &Dec) -> Ordering {
        self.0.cmp(&o.0)
    }
}
impl std::hash::Hash for Dec {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        // Numerically equal values must hash equal regardless of scale.
        self.0.normalize().hash(h)
    }
}

impl Add for Dec {
    type Output = Dec;
    #[inline]
    fn add(self, o: Dec) -> Dec {
        Dec(self.0 + o.0)
    }
}
impl Sub for Dec {
    type Output = Dec;
    #[inline]
    fn sub(self, o: Dec) -> Dec {
        Dec(self.0 - o.0)
    }
}
impl Mul for Dec {
    type Output = Dec;
    #[inline]
    fn mul(self, o: Dec) -> Dec {
        Dec(self.0 * o.0)
    }
}
impl Div for Dec {
    type Output = Dec;
    #[inline]
    fn div(self, o: Dec) -> Dec {
        Dec(self.0 / o.0)
    }
}
/// C# `decimal % decimal`: the remainder has the sign of the dividend.
impl Rem for Dec {
    type Output = Dec;
    fn rem(self, o: Dec) -> Dec {
        Dec(self.0 % o.0)
    }
}
impl Neg for Dec {
    type Output = Dec;
    #[inline]
    fn neg(self) -> Dec {
        Dec(-self.0)
    }
}
impl AddAssign for Dec {
    #[inline]
    fn add_assign(&mut self, o: Dec) {
        self.0 += o.0
    }
}
impl SubAssign for Dec {
    #[inline]
    fn sub_assign(&mut self, o: Dec) {
        self.0 -= o.0
    }
}
impl MulAssign for Dec {
    #[inline]
    fn mul_assign(&mut self, o: Dec) {
        self.0 *= o.0
    }
}

impl fmt::Debug for Dec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.normalize())
    }
}
impl fmt::Display for Dec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.normalize())
    }
}
