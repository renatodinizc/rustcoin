use crate::error::EncodingError;
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, BitAnd, Mul, Rem, ShrAssign, Sub};

// Eight 64-bit limbs, most significant first, like digits written on paper.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct U512(pub [u64; 8]);

impl U512 {
    /// Reads up to 64 big-endian bytes. An empty slice represents zero.
    /// Returns an error if the input exceeds 64 bytes.
    pub fn from_be_bytes(bytes: &[u8]) -> Result<Self, EncodingError> {
        if bytes.len() > 64 {
            return Err(EncodingError::InvalidLength {
                length: bytes.len(),
            });
        }

        let mut padded = [0; 64];
        padded[64 - bytes.len()..].copy_from_slice(bytes);
        let (limbs, _) = padded.as_chunks::<8>();
        Ok(Self(std::array::from_fn(|i| u64::from_be_bytes(limbs[i]))))
    }

    pub fn to_be_bytes(self) -> [u8; 64] {
        std::array::from_fn(|i| self.0[i / 8].to_be_bytes()[i % 8])
    }

    /// Reads up to 64 little-endian bytes. An empty slice represents zero.
    /// Returns an error if the input exceeds 64 bytes.
    pub fn from_le_bytes(bytes: &[u8]) -> Result<Self, EncodingError> {
        if bytes.len() > 64 {
            return Err(EncodingError::InvalidLength {
                length: bytes.len(),
            });
        }

        // [2, 1] in little-endian is 258. Our big-endian reader needs [1, 2].
        // Copy the borrowed input so reversing it does not change the caller's bytes.
        let mut reversed = bytes.to_vec();
        reversed.reverse();
        Self::from_be_bytes(&reversed)
    }

    /// Returns all 64 bytes, least significant first, with zero padding last.
    pub fn to_le_bytes(self) -> [u8; 64] {
        let mut bytes = self.to_be_bytes();
        bytes.reverse();
        bytes
    }
}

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
        assert!(
            modulus != 0,
            "attempt to calculate the remainder with a divisor of zero"
        );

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
    use std::assert_matches;

    use super::*;
    use crate::secp256k1::{GX, GY, P};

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
    fn bytes_are_big_endian() {
        let mut expected = [0; 64];
        expected[62] = 0x01;
        expected[63] = 0xf4;
        assert_eq!(U512::from(500).to_be_bytes(), expected);

        let gx = GX.to_be_bytes();
        assert_eq!(gx[..32], [0; 32]);
        assert_eq!(gx[32..34], [0x79, 0xbe]);

        assert_eq!(U512::from_be_bytes(&[0x01, 0xf4]).unwrap(), U512::from(500));
        assert_eq!(U512::from_be_bytes(&gx[32..]).unwrap(), GX);
        assert_eq!(U512::from_be_bytes(&[]).unwrap(), U512::from(0));
        assert_eq!(
            U512::from_be_bytes(&[0xff; 64]).unwrap(),
            U512([u64::MAX; 8])
        );
        assert_matches!(
            U512::from_be_bytes(&[0; 65]),
            Err(EncodingError::InvalidLength { length: 65 })
        );
    }

    #[test]
    fn bytes_are_little_endian() {
        assert_eq!(U512::from_le_bytes(&[2, 1]).unwrap(), U512::from(258));
        assert_eq!(U512::from_le_bytes(&[]).unwrap(), U512::from(0));
        assert_eq!(U512::from(0).to_le_bytes(), [0; 64]);

        // Exercise both ends of U512, including zero padding between them.
        let number = U512([1, 0, 0, 0, 0, 0, 0, 258]);
        let mut bytes = [0; 64];
        bytes[..2].copy_from_slice(&[2, 1]);
        bytes[56] = 1;
        assert_eq!(number.to_le_bytes(), bytes);
        assert_eq!(U512::from_le_bytes(&bytes).unwrap(), number);
        assert_eq!(U512([u64::MAX; 8]).to_le_bytes(), [0xff; 64]);
        assert_eq!(
            U512::from_le_bytes(&[0xff; 64]).unwrap(),
            U512([u64::MAX; 8])
        );
        assert_matches!(
            U512::from_le_bytes(&[0; 65]),
            Err(EncodingError::InvalidLength { length: 65 })
        );
    }

    #[test]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn subtraction_below_zero_panics() {
        let _ = U512::from(0) - U512::from(1);
    }
}
