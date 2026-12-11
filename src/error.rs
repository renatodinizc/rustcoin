use thiserror::Error;

use crate::{elliptic_curve::EllipticCurve, finite_field::FieldElement, u512::U512};

#[derive(Debug, Error)]
pub enum EncodingError {
    #[error("byte length {length} exceeds U512's 64-byte capacity")]
    InvalidLength { length: usize },
}

#[derive(Debug, Error)]
pub enum FiniteFieldError {
    #[error("num {num} must be less than the prime {prime}")]
    NumOutOfRange { num: U512, prime: U512 },
    #[error("cannot combine elements of different fields: F{left} and F{right}")]
    PrimeMismatch { left: U512, right: U512 },
    #[error("division by zero")]
    DivisionByZero,
}

#[derive(Debug, Error)]
pub enum EllipticCurveError {
    #[error("({}, {}) is not on the curve y^2 = x^3 + {}x + {}", x.num(), y.num(), a.num(), b.num())]
    NotOnCurve {
        x: FieldElement,
        y: FieldElement,
        a: FieldElement,
        b: FieldElement,
    },

    #[error(
        "points are on different curves: y^2 = x^3 + {}x + {} and y^2 = x^3 + {}x + {}",
        left.a.num(), left.b.num(), right.a.num(), right.b.num()
    )]
    CurveMismatch {
        left: EllipticCurve,
        right: EllipticCurve,
    },

    #[error("SEC must be 04 followed by 64 bytes, or 02 or 03 followed by 32 bytes")]
    InvalidSec,

    #[error(transparent)]
    FiniteField(#[from] FiniteFieldError),
}
