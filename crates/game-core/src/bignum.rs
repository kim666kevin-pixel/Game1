use serde::{Deserialize, Serialize};

/// Arbitrary-scale scientific number representation supporting > 1e308 without NaN/Infinity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BigNumber {
    pub mantissa: f64,
    pub exponent: i64,
}

impl Default for BigNumber {
    fn default() -> Self {
        Self::zero()
    }
}

impl BigNumber {
    pub const fn zero() -> Self {
        Self {
            mantissa: 0.0,
            exponent: 0,
        }
    }

    pub fn from_f64(value: f64) -> Self {
        if !value.is_finite() || value == 0.0 {
            return Self::zero();
        }
        let exp = value.abs().log10().floor() as i64;
        let mant = value / 10f64.powi(exp as i32);
        Self {
            mantissa: mant,
            exponent: exp,
        }
        .normalize()
    }

    pub fn normalize(mut self) -> Self {
        if !self.mantissa.is_finite() || self.mantissa == 0.0 {
            return Self::zero();
        }
        while self.mantissa.abs() >= 10.0 {
            self.mantissa /= 10.0;
            self.exponent += 1;
        }
        while self.mantissa.abs() < 1.0 {
            self.mantissa *= 10.0;
            self.exponent -= 1;
        }
        self
    }

    pub fn add(self, other: Self) -> Self {
        if self.mantissa == 0.0 {
            return other;
        }
        if other.mantissa == 0.0 {
            return self;
        }
        let (big, small) = if self.exponent >= other.exponent {
            (self, other)
        } else {
            (other, self)
        };
        let diff = big.exponent - small.exponent;
        if diff > 15 {
            return big;
        }
        let sum = big.mantissa + small.mantissa * 10f64.powi(-(diff as i32));
        Self {
            mantissa: sum,
            exponent: big.exponent,
        }
        .normalize()
    }

    pub fn mul(self, other: Self) -> Self {
        if self.mantissa == 0.0 || other.mantissa == 0.0 {
            return Self::zero();
        }
        Self {
            mantissa: self.mantissa * other.mantissa,
            exponent: self.exponent + other.exponent,
        }
        .normalize()
    }

    pub fn to_f64_clamped(self) -> f64 {
        if self.mantissa == 0.0 {
            return 0.0;
        }
        if self.exponent > 308 {
            return f64::MAX;
        }
        if self.exponent < -308 {
            return 0.0;
        }
        self.mantissa * 10f64.powi(self.exponent as i32)
    }

    pub fn format_short(self) -> String {
        if self.mantissa == 0.0 {
            return "0".to_string();
        }
        if self.exponent < 3 && self.exponent >= 0 {
            return format!("{:.1}", self.to_f64_clamped());
        }
        if self.exponent < 15 {
            let (suffix, shift) = match self.exponent {
                3..=5 => ("k", 3),
                6..=8 => ("M", 6),
                9..=11 => ("B", 9),
                _ => ("T", 12),
            };
            let scaled = self.mantissa * 10f64.powi((self.exponent - shift) as i32);
            return format!("{scaled:.2}{suffix}");
        }
        format!("{:.2}e{}", self.mantissa, self.exponent)
    }

    pub fn gte(self, other: Self) -> bool {
        if self.mantissa == 0.0 && other.mantissa == 0.0 {
            return true;
        }
        if self.mantissa >= 0.0 && other.mantissa < 0.0 {
            return true;
        }
        if self.mantissa < 0.0 && other.mantissa >= 0.0 {
            return false;
        }
        if self.exponent != other.exponent {
            if self.mantissa >= 0.0 {
                self.exponent > other.exponent
            } else {
                self.exponent < other.exponent
            }
        } else {
            self.mantissa >= other.mantissa
        }
    }

    pub fn sub_clamped(self, other: Self) -> Self {
        if !self.gte(other) {
            return Self::zero();
        }
        if other.mantissa == 0.0 {
            return self;
        }
        let diff = self.exponent - other.exponent;
        if diff > 15 {
            return self;
        }
        let res = self.mantissa - other.mantissa * 10f64.powi(-(diff as i32));
        if res <= 0.0 {
            Self::zero()
        } else {
            Self {
                mantissa: res,
                exponent: self.exponent,
            }
            .normalize()
        }
    }
}

/// Power-law softcap preventing runaway multiplier explosion: T + (x - T)^p for x > T.
pub fn softcap(value: f64, threshold: f64, power: f64) -> f64 {
    if !value.is_finite() || value <= threshold {
        return value.max(0.0);
    }
    let clamped_p = power.clamp(0.1, 0.99);
    threshold + (value - threshold).powf(clamped_p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bignum_add_mul_and_format() {
        let a = BigNumber::from_f64(14_200.0);
        let b = BigNumber::from_f64(800.0);
        assert_eq!(a.add(b).format_short(), "15.00k");
        let prod = BigNumber::from_f64(1e200).mul(BigNumber::from_f64(1e200));
        assert_eq!(prod.exponent, 400);
        assert!(prod.mantissa.is_finite());
    }

    #[test]
    fn softcap_attenuates_above_threshold() {
        assert_eq!(softcap(50.0, 100.0, 0.5), 50.0);
        assert!((softcap(200.0, 100.0, 0.5) - 110.0).abs() < 1e-6);
    }

    #[test]
    fn bignum_compare_and_sub_clamped() {
        let a = BigNumber::from_f64(500.0);
        let b = BigNumber::from_f64(120.0);
        assert!(a.gte(b));
        assert!(!b.gte(a));
        assert_eq!(a.sub_clamped(b).format_short(), "380.0");
        assert_eq!(b.sub_clamped(a), BigNumber::zero());
    }
}
