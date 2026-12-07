use thiserror::Error;

use crate::{elliptic_curve::EllipticCurve, finite_field::FieldElement, u512::U512};

#[derive(Debug, Error)]
pub enum FiniteFieldError {
    #[error("num {num} not in field range 0 to {}", *prime - U512::from(1))]
    NumOutOfRange { num: U512, prime: U512 },
    #[error("cannot combine elements of different fields: F{left} and F{right}")]
    PrimeMismatch { left: U512, right: U512 },
    #[error("division by zero")]
    DivisionByZero,
}

#[derive(Debug, Error)]
pub enum EllipticCurveError {
    #[error("({x:?}, {y:?}) is not on the curve y^2 = x^3 + {a:?}x + {b:?}")]
    NotOnCurve {
        x: FieldElement,
        y: FieldElement,
        a: FieldElement,
        b: FieldElement,
    },

    #[error("points are on different curves: {left:?} and {right:?}")]
    CurveMismatch {
        left: EllipticCurve,
        right: EllipticCurve,
    },

    #[error(transparent)]
    FiniteField(#[from] FiniteFieldError),
}
