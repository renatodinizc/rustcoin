use crate::{error::EllipticCurveError, finite_field::FieldElement, u512::U512};
use std::ops::{Add, Mul};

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

pub const N: U512 = U512([
    0,
    0,
    0,
    0,
    0xffffffffffffffff,
    0xfffffffffffffffe,
    0xbaaedce6af48a03b,
    0xbfd25e8cd0364141,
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

/// An elliptic curve y^2 = x^3 + ax + b, identified by its coefficients a and b.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct EllipticCurve {
    pub a: FieldElement,
    pub b: FieldElement,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct EllipticPoint {
    curve: EllipticCurve,
    coords: Option<(FieldElement, FieldElement)>,
}

impl EllipticPoint {
    pub fn new(
        curve: EllipticCurve,
        coords: Option<(FieldElement, FieldElement)>,
    ) -> Result<Self, EllipticCurveError> {
        if let Some((x, y)) = coords
            && y.pow(2) != x.pow(3) + curve.a * x + curve.b
        {
            return Err(EllipticCurveError::NotOnCurve {
                x,
                y,
                a: curve.a,
                b: curve.b,
            });
        }

        Ok(Self { curve, coords })
    }

    pub fn secp256k1(
        coords: Option<(FieldElement, FieldElement)>,
    ) -> Result<Self, EllipticCurveError> {
        let curve = EllipticCurve {
            a: FieldElement::new(U512::from(0), P).expect("0 is below P"),
            b: FieldElement::new(U512::from(7), P).expect("7 is below P"),
        };

        Self::new(curve, coords)
    }

    pub fn g() -> Self {
        let x = FieldElement::new(GX, P).expect("GX is below P");
        let y = FieldElement::new(GY, P).expect("GY is below P");
        EllipticPoint::secp256k1(Some((x, y))).expect("G is on the curve")
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, EllipticCurveError> {
        if self.curve != rhs.curve {
            return Err(EllipticCurveError::CurveMismatch {
                left: self.curve,
                right: rhs.curve,
            });
        }

        match (self.coords, rhs.coords) {
            // P1 is the point at infinity (the identity): P1 + P2 = P2.
            (None, _) => Ok(rhs),
            // P2 is the point at infinity (the identity): P1 + P2 = P1.
            (_, None) => Ok(self),
            // Additive inverses (same x, opposite y): the line is vertical, so the sum is infinity.
            (Some((x1, y1)), Some((x2, y2))) if x1 == x2 && y1 != y2 => Self::new(self.curve, None),
            // Different x: draw the line through both points, reflect its third intersection.
            (Some((x1, y1)), Some((x2, y2))) if x1 != x2 => {
                let slope = (y2 - y1) / (x2 - x1);
                let x3 = slope.pow(2) - x1 - x2;
                let y3 = slope * (x1 - x3) - y1;

                Self::new(self.curve, Some((x3, y3)))
            }
            // Same point, y ≠ 0: use the tangent line, reflect its other intersection.
            (Some((x1, y1)), Some((x2, y2))) if x1 == x2 && y1 == y2 && !y1.is_zero() => {
                // Tangent slope: dy/dx = (3x² + a) / (2y).
                let slope = (3 * x1.pow(2) + self.curve.a) / (2 * y1);
                let x3 = slope.pow(2) - x1 - x2;
                let y3 = slope * (x1 - x3) - y1;

                Self::new(self.curve, Some((x3, y3)))
            }
            // Same point, y = 0: the tangent is vertical, so the sum is infinity.
            (Some((x1, y1)), Some((x2, y2))) if x1 == x2 && y1 == y2 && y1.is_zero() => {
                Self::new(self.curve, None)
            }
            // The arms above cover every combination of two points.
            _ => unreachable!(),
        }
    }
}

impl Add for EllipticPoint {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        self.checked_add(rhs)
            .expect("operands of + should be on the same curve")
    }
}

impl Mul<EllipticPoint> for U512 {
    type Output = EllipticPoint;

    /// Double-and-add: walk k's bits from lowest to highest, doubling `current`
    /// each step and adding it to `result` when the bit is 1.
    fn mul(self, rhs: EllipticPoint) -> EllipticPoint {
        let mut k = self;
        let mut current = rhs;
        let mut result = EllipticPoint {
            curve: rhs.curve,
            coords: None,
        };

        while k > 0 {
            if k & 1 == 1 {
                result = result + current;
            }
            current = current + current;
            k >>= 1;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    fn fe(num: u32) -> FieldElement {
        FieldElement::new(U512::from(num), U512::from(223)).unwrap()
    }

    fn curve() -> EllipticCurve {
        EllipticCurve { a: fe(0), b: fe(7) }
    }

    fn point(x: u32, y: u32) -> EllipticPoint {
        EllipticPoint::new(curve(), Some((fe(x), fe(y)))).unwrap()
    }

    fn infinity() -> EllipticPoint {
        EllipticPoint::new(curve(), None).unwrap()
    }

    #[test]
    fn points_on_the_curve() {
        for (x, y) in [(192, 105), (17, 56), (1, 193)] {
            assert!(
                EllipticPoint::new(curve(), Some((fe(x), fe(y)))).is_ok(),
                "({x}, {y})"
            );
        }
        for (x, y) in [(200, 119), (42, 99)] {
            assert_matches!(
                EllipticPoint::new(curve(), Some((fe(x), fe(y)))),
                Err(EllipticCurveError::NotOnCurve { .. }),
                "({x}, {y})"
            );
        }
    }

    #[test]
    fn not_equal() {
        assert!(point(192, 105) != point(17, 56));
        assert!(!(point(192, 105) != point(192, 105)));
    }

    #[test]
    fn infinity_is_the_identity() {
        assert_eq!(point(192, 105) + infinity(), point(192, 105));
        assert_eq!(infinity() + point(17, 56), point(17, 56));
    }

    #[test]
    fn additive_inverses() {
        assert_eq!(point(192, 105) + point(192, 118), infinity());
    }

    #[test]
    fn different_x() {
        let additions = [
            ((170, 142), (60, 139), (220, 181)),
            ((47, 71), (17, 56), (215, 68)),
            ((143, 98), (76, 66), (47, 71)),
            ((192, 105), (17, 56), (170, 142)),
            ((47, 71), (117, 141), (60, 139)),
        ];
        for ((x1, y1), (x2, y2), (x3, y3)) in additions {
            assert_eq!(point(x1, y1) + point(x2, y2), point(x3, y3));
        }
    }

    #[test]
    fn same_point() {
        let doublings = [
            ((192, 105), (49, 71)),
            ((143, 98), (64, 168)),
            ((47, 71), (36, 111)),
        ];
        for ((x1, y1), (x3, y3)) in doublings {
            assert_eq!(point(x1, y1) + point(x1, y1), point(x3, y3));
        }
    }

    #[test]
    fn vertical_tangent_gives_infinity() {
        assert_eq!(point(6, 0) + point(6, 0), infinity());
    }

    #[test]
    fn scalar_multiplication() {
        let p = point(47, 71);
        assert_eq!(U512::from(4) * p, point(194, 51));
        assert_eq!(U512::from(8) * p, point(116, 55));
        assert_eq!(U512::from(21) * p, infinity());
    }

    #[test]
    fn group_generated_by_15_86_has_order_7() {
        let p = point(15, 86);
        for k in 1..7 {
            assert_ne!(U512::from(k) * p, infinity(), "{k}");
        }
        assert_eq!(U512::from(7) * p, infinity());
    }

    #[test]
    fn rejects_points_on_different_curves() {
        let other = EllipticCurve { a: fe(1), b: fe(7) };
        let p = EllipticPoint::new(other, None).unwrap();
        assert_matches!(
            point(192, 105).checked_add(p),
            Err(EllipticCurveError::CurveMismatch { .. })
        );
    }

    #[test]
    fn n_times_g_is_infinity() {
        assert_eq!(
            N * EllipticPoint::g(),
            EllipticPoint::secp256k1(None).unwrap()
        );
    }
}
