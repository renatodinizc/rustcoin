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

    pub fn is_zero(self) -> bool {
        self.num == 0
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

// Making impl Mul for u32
impl Mul<FieldElement> for u32 {
    type Output = FieldElement;

    fn mul(self, rhs: FieldElement) -> FieldElement {
        let scalar_as_field_element = FieldElement {
            num: self % rhs.prime,
            prime: rhs.prime,
        };

        scalar_as_field_element * rhs
    }
}

// Simply swaps position since we defined above only u32 * FieldElement
impl Mul<u32> for FieldElement {
    type Output = Self;

    fn mul(self, rhs: u32) -> Self {
        rhs * self
    }
}

impl Div for FieldElement {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        self.checked_div(rhs)
            .expect("divisor should be nonzero and in the same field")
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    fn fe(num: u32, prime: u32) -> FieldElement {
        FieldElement::new(num, prime).unwrap()
    }

    #[test]
    fn rejects_num_outside_field_range() {
        assert_matches!(
            FieldElement::new(13, 13),
            Err(FiniteFieldError::NumOutOfRange { num: 13, prime: 13 })
        );
    }

    #[test]
    fn not_equal() {
        let a = fe(7, 13);
        let b = fe(6, 13);
        assert!(a != b);
        assert!(!(a != a));
    }

    #[test]
    fn addition_and_subtraction_in_f57() {
        let f = |n| fe(n, 57);
        assert_eq!(f(44) + f(33), f(20));
        assert_eq!(f(9) - f(29), f(37));
        assert_eq!(f(17) + f(42) + f(49), f(51));
        assert_eq!(f(52) - f(30) - f(38), f(41));
    }

    #[test]
    fn multiplication_and_exponentiation_in_f97() {
        let f = |n| fe(n, 97);
        assert_eq!(f(95) * f(45) * f(31), f(23));
        assert_eq!(f(17) * f(13) * f(19) * f(44), f(68));
        assert_eq!(f(12).pow(7) * f(77).pow(49), f(63));
    }

    #[test]
    fn multiplying_by_k_permutes_f19() {
        let f = |n| fe(n, 19);
        for k in [1, 3, 7, 13, 18] {
            let products: Vec<FieldElement> = (0..19).map(|i| f(k) * f(i)).collect();
            for n in 0..19 {
                assert!(products.contains(&f(n)), "k = {k}: {n} is missing");
            }
        }
    }

    #[test]
    fn fermats_little_theorem() {
        for p in [7, 11, 17, 31] {
            for n in 1..p {
                assert_eq!(
                    fe(n, p).pow(i64::from(p) - 1),
                    fe(1, p),
                    "{n}^({p}-1) in F{p}"
                );
            }
        }
    }

    #[test]
    fn division_and_negative_exponents_in_f31() {
        let f = |n| fe(n, 31);
        assert_eq!(f(3) / f(24), f(4));
        assert_eq!(f(17).pow(-3), f(29));
        assert_eq!(f(4).pow(-4) * f(11), f(13));
    }

    #[test]
    fn rejects_elements_of_different_fields() {
        assert_matches!(
            fe(1, 13).checked_add(fe(1, 7)),
            Err(FiniteFieldError::PrimeMismatch { left: 13, right: 7 })
        );
    }

    #[test]
    fn rejects_division_by_zero() {
        assert_matches!(
            fe(2, 19).checked_div(fe(0, 19)),
            Err(FiniteFieldError::DivisionByZero)
        );
    }
}
