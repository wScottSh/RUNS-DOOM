//! Fixed-point arithmetic for Doom's deterministic physics.
//!
//! Doom uses 16.16 fixed-point numbers for all physics calculations
//! to ensure deterministic behavior across different systems.

/// Fixed-point number with 16 fractional bits (16.16 format).
/// This matches Doom's original `fixed_t` type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed(pub i32);

impl Fixed {
    /// Number of fractional bits
    pub const FRACBITS: i32 = 16;
    /// Value of 1.0 in fixed-point
    pub const FRACUNIT: i32 = 1 << Self::FRACBITS;
    
    /// Create a fixed-point number from an integer.
    #[inline]
    pub const fn from_int(n: i32) -> Self {
        Self(n << Self::FRACBITS)
    }
    
    /// Create a fixed-point number from a raw value.
    #[inline]
    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }
    
    /// Convert to integer (truncates fractional part).
    #[inline]
    pub const fn to_int(self) -> i32 {
        self.0 >> Self::FRACBITS
    }
    
    /// Get the raw fixed-point value.
    #[inline]
    pub const fn raw(self) -> i32 {
        self.0
    }
    
    /// Multiply two fixed-point numbers.
    #[inline]
    pub fn mul(self, other: Self) -> Self {
        Self(((self.0 as i64 * other.0 as i64) >> Self::FRACBITS) as i32)
    }
    
    /// Divide two fixed-point numbers.
    #[inline]
    pub fn div(self, other: Self) -> Self {
        if other.0 == 0 {
            return Self(i32::MAX); // Doom's behavior on division by zero
        }
        Self((((self.0 as i64) << Self::FRACBITS) / other.0 as i64) as i32)
    }
}

impl std::ops::Add for Fixed {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self(self.0.wrapping_add(other.0))
    }
}

impl std::ops::Sub for Fixed {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self(self.0.wrapping_sub(other.0))
    }
}

impl std::ops::Neg for Fixed {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// Binary Angle Measurement (BAM) for Doom's angle system.
/// Full circle = 0xFFFFFFFF, stored as u32.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Angle(pub u32);

impl Angle {
    /// 0 degrees (east)
    pub const ANG0: Self = Self(0);
    /// 45 degrees
    pub const ANG45: Self = Self(0x20000000);
    /// 90 degrees (north)
    pub const ANG90: Self = Self(0x40000000);
    /// 180 degrees (west)
    pub const ANG180: Self = Self(0x80000000);
    /// 270 degrees (south)
    pub const ANG270: Self = Self(0xC0000000);
    
    /// Create angle from degrees.
    pub fn from_degrees(deg: f64) -> Self {
        Self(((deg / 360.0) * (u32::MAX as f64)) as u32)
    }
    
    /// Convert to degrees.
    pub fn to_degrees(self) -> f64 {
        (self.0 as f64 / u32::MAX as f64) * 360.0
    }
}

impl std::ops::Add for Angle {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self(self.0.wrapping_add(other.0))
    }
}

impl std::ops::Sub for Angle {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self(self.0.wrapping_sub(other.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fixed_from_int() {
        assert_eq!(Fixed::from_int(1).raw(), 65536);
        assert_eq!(Fixed::from_int(10).raw(), 655360);
        assert_eq!(Fixed::from_int(-5).raw(), -327680);
    }
    
    #[test]
    fn test_fixed_to_int() {
        assert_eq!(Fixed::from_int(7).to_int(), 7);
        assert_eq!(Fixed::from_raw(65536 + 32768).to_int(), 1); // 1.5 truncates to 1
    }
    
    #[test]
    fn test_fixed_mul() {
        let a = Fixed::from_int(3);
        let b = Fixed::from_int(4);
        assert_eq!(a.mul(b).to_int(), 12);
        
        // Test fractional: 1.5 * 2 = 3
        let half = Fixed::from_raw(65536 + 32768); // 1.5
        let two = Fixed::from_int(2);
        assert_eq!(half.mul(two).to_int(), 3);
    }
    
    #[test]
    fn test_angle_degrees() {
        let a = Angle::from_degrees(90.0);
        assert!((a.to_degrees() - 90.0).abs() < 0.001);
    }
}
