use crate::error::FiniteFieldError;
use std::ops::{Add, Div, Mul, Sub};

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct FieldElement {
    num: u32,
    prime: u32,
}

impl FieldElement {
    pub fn new(num: u32, prime: u32) -> Result<Self, FiniteFieldError> {
        if num >= prime {
            return Err(FiniteFieldError::NumOutOfRange { num, prime });
        }

        Ok(Self { num, prime })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, FiniteFieldError> {
        if self.prime != rhs.prime {
            return Err(FiniteFieldError::PrimeMismatch {
                left: self.prime,
                right: rhs.prime,
            });
        }

        Ok(Self {
            num: (self.num + rhs.num) % self.prime,
            prime: self.prime,
        })
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, FiniteFieldError> {
        if self.prime != rhs.prime {
            return Err(FiniteFieldError::PrimeMismatch {
                left: self.prime,
                right: rhs.prime,
            });
        }

        // Adding `prime` first keeps the u32 from going below zero
        // and doesn't change the result mod prime.
        Ok(Self {
            num: (self.num + self.prime - rhs.num) % self.prime,
            prime: self.prime,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, FiniteFieldError> {
        if self.prime != rhs.prime {
            return Err(FiniteFieldError::PrimeMismatch {
                left: self.prime,
                right: rhs.prime,
            });
        }

        Ok(Self {
            num: (self.num * rhs.num) % self.prime,
            prime: self.prime,
        })
    }

    pub fn pow(self, exp: i64) -> Self {
        // a^(p-1) = 1 (Fermat), so only exp mod (p-1) matters.
        // rem_euclid keeps it in 0..=p-2, turning negative exponents positive.
        let n = exp.rem_euclid(self.prime as i64 - 1) as u32;

        let mut result = Self {
            num: 1,
            prime: self.prime,
        };

        // Use multiplication so the result stops growing
        // with the exponent and overflowing u32.
        for _ in 0..n {
            result = result * self;
        }

        result
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, FiniteFieldError> {
        if rhs.num == 0 {
            return Err(FiniteFieldError::DivisionByZero);
        }

        if self.prime != rhs.prime {
            return Err(FiniteFieldError::PrimeMismatch {
                left: self.prime,
                right: rhs.prime,
            });
        }

        // a/b = a * b^-1, and pow(-1) gives b^(p-2) by Fermat's little theorem.
        Ok(self * rhs.pow(-1))
    }
}

impl Add for FieldElement {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.checked_add(rhs)
            .expect("operands of + should be in the same field")
    }
}

impl Sub for FieldElement {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.checked_sub(rhs)
            .expect("operands of - should be in the same field")
    }
}

impl Mul for FieldElement {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.checked_mul(rhs)
            .expect("operands of * should be in the same field")
    }
}

impl Div for FieldElement {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self.checked_div(rhs)
            .expect("divisor should be nonzero and in the same field")
    }
}
