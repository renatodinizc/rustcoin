use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, BitAnd, Mul, Rem, ShrAssign, Sub};

// Eight 64-bit limbs, most significant first, like digits written on paper.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct U512(pub [u64; 8]);

impl From<u32> for U512 {
    fn from(value: u32) -> Self {
        Self([0, 0, 0, 0, 0, 0, 0, u64::from(value)])
    }
}

impl PartialEq<u32> for U512 {
    fn eq(&self, other: &u32) -> bool {
        *self == Self::from(*other)
    }
}

impl PartialOrd<u32> for U512 {
    fn partial_cmp(&self, other: &u32) -> Option<Ordering> {
        self.partial_cmp(&Self::from(*other))
    }
}

impl Add for U512 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        let mut sum = [0; 8];
        let mut carry = 0;
        for i in (0..8).rev() {
            let s = self.0[i] as u128 + rhs.0[i] as u128 + carry;
            sum[i] = s as u64;
            carry = s >> 64;
        }
        assert!(carry == 0, "attempt to add with overflow");
        Self(sum)
    }
}

impl Sub for U512 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        let mut diff = [0; 8];
        let mut borrow = false;
        for i in (0..8).rev() {
            let (d, b1) = self.0[i].overflowing_sub(rhs.0[i]);
            let (d, b2) = d.overflowing_sub(borrow as u64);
            diff[i] = d;
            borrow = b1 || b2;
        }
        assert!(!borrow, "attempt to subtract with overflow");
        Self(diff)
    }
}

impl Mul for U512 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let mut product = [0; 16];
        for i in (0..8).rev() {
            let mut carry = 0;
            for j in (0..8).rev() {
                let p = self.0[i] as u128 * rhs.0[j] as u128 + product[i + j + 1] as u128 + carry;
                product[i + j + 1] = p as u64;
                carry = p >> 64;
            }
            product[i] = carry as u64;
        }
        assert!(product[..8] == [0; 8], "attempt to multiply with overflow");
        Self(std::array::from_fn(|i| product[i + 8]))
    }
}

impl Rem for U512 {
    type Output = Self;

    // Long division, one bit at a time.
    fn rem(self, modulus: Self) -> Self {
        let mut r = Self::from(0);
        for limb in self.0 {
            for bit in (0..64).rev() {
                r = r + r;
                r.0[7] |= (limb >> bit) & 1;
                if r >= modulus {
                    r = r - modulus;
                }
            }
        }
        r
    }
}

impl BitAnd<u32> for U512 {
    type Output = u32;

    fn bitand(self, rhs: u32) -> u32 {
        self.0[7] as u32 & rhs
    }
}

impl ShrAssign<u32> for U512 {
    fn shr_assign(&mut self, shift: u32) {
        for _ in 0..shift {
            let mut carry = 0;
            for limb in &mut self.0 {
                let low_bit = *limb & 1;
                *limb = (*limb >> 1) | (carry << 63);
                carry = low_bit;
            }
        }
    }
}

impl fmt::Display for U512 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut n = *self;
        let mut digits = String::new();
        loop {
            let mut rem = 0;
            for limb in &mut n.0 {
                let current = (rem << 64) | *limb as u128;
                *limb = (current / 10) as u64;
                rem = current % 10;
            }
            digits.insert(0, char::from(b'0' + rem as u8));
            if n == 0 {
                break;
            }
        }
        f.write_str(&digits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: U512 = U512([
        0,
        0,
        0,
        0,
        0xffffffffffffffff,
        0xffffffffffffffff,
        0xffffffffffffffff,
        0xfffffffefffffc2f,
    ]);
    const GX: U512 = U512([
        0,
        0,
        0,
        0,
        0x79be667ef9dcbbac,
        0x55a06295ce870b07,
        0x029bfcdb2dce28d9,
        0x59f2815b16f81798,
    ]);
    const GY: U512 = U512([
        0,
        0,
        0,
        0,
        0x483ada7726a3c465,
        0x5da4fbfc0e1108a8,
        0xfd17b448a6855419,
        0x9c47d08ffb10d4b8,
    ]);

    #[test]
    fn carries_cross_limbs() {
        let max = U512([0, 0, 0, 0, 0, 0, 0, u64::MAX]);
        let two_to_the_64 = U512([0, 0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(max + U512::from(1), two_to_the_64);
        assert_eq!(two_to_the_64 - U512::from(1), max);
        assert_eq!(max * max, U512([0, 0, 0, 0, 0, 0, u64::MAX - 1, 1]));

        let mut k = two_to_the_64;
        k >>= 1;
        assert_eq!(k, U512([0, 0, 0, 0, 0, 0, 0, 1 << 63]));
    }

    #[test]
    fn generator_is_on_secp256k1() {
        assert_eq!((GY * GY) % P, ((GX * GX) % P * GX + U512::from(7)) % P);
    }

    #[test]
    fn displays_in_decimal() {
        assert_eq!(U512::from(0).to_string(), "0");
        assert_eq!(U512::from(223).to_string(), "223");
        assert_eq!(
            GX.to_string(),
            "55066263022277343669578718895168534326250603453777594175500187360389116729240"
        );
    }

    #[test]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn subtraction_below_zero_panics() {
        let _ = U512::from(0) - U512::from(1);
    }
}
