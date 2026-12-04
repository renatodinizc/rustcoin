use crate::error::EllipticCurveError;
use std::ops::Add;

/// An elliptic curve y^2 = x^3 + ax + b, identified by its coefficients a and b.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct EllipticCurve {
    pub a: i64,
    pub b: i64,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct EllipticPoint {
    curve: EllipticCurve,
    coords: Option<(i64, i64)>,
}

impl EllipticPoint {
    pub fn new(
        curve: EllipticCurve,
        coords: Option<(i64, i64)>,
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
            (Some((x1, y1)), Some((x2, y2))) if x1 == x2 && y1 == y2 && y1 != 0 => {
                // Tangent slope: dy/dx = (3x² + a) / (2y).
                let slope = (3 * x1.pow(2) + self.curve.a) / (2 * y1);
                let x3 = slope.pow(2) - x1 - x2;
                let y3 = slope * (x1 - x3) - y1;

                Self::new(self.curve, Some((x3, y3)))
            }
            // Same point, y = 0: the tangent is vertical, so the sum is infinity.
            (Some((x1, y1)), Some((x2, y2))) if x1 == x2 && y1 == y2 && y1 == 0 => {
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

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;

    const CURVE: EllipticCurve = EllipticCurve { a: 5, b: 7 };

    fn point(x: i64, y: i64) -> EllipticPoint {
        EllipticPoint::new(CURVE, Some((x, y))).unwrap()
    }

    fn infinity() -> EllipticPoint {
        EllipticPoint::new(CURVE, None).unwrap()
    }

    #[test]
    fn points_on_the_curve() {
        assert!(EllipticPoint::new(CURVE, Some((-1, -1))).is_ok());
        assert!(EllipticPoint::new(CURVE, Some((18, 77))).is_ok());
        assert_matches!(
            EllipticPoint::new(CURVE, Some((2, 4))),
            Err(EllipticCurveError::NotOnCurve { x: 2, y: 4, .. })
        );
        assert_matches!(
            EllipticPoint::new(CURVE, Some((5, 7))),
            Err(EllipticCurveError::NotOnCurve { x: 5, y: 7, .. })
        );
    }

    #[test]
    fn not_equal() {
        let p1 = point(-1, -1);
        let p2 = point(-1, 1);
        assert!(p1 != p2);
        assert!(!(p1 != p1));
    }

    #[test]
    fn infinity_is_the_identity() {
        assert_eq!(point(-1, -1) + infinity(), point(-1, -1));
        assert_eq!(infinity() + point(-1, 1), point(-1, 1));
    }

    #[test]
    fn additive_inverses() {
        assert_eq!(point(-1, -1) + point(-1, 1), infinity());
    }

    #[test]
    fn different_x() {
        assert_eq!(point(2, 5) + point(-1, -1), point(3, -7));
    }

    #[test]
    fn same_point() {
        assert_eq!(point(-1, -1) + point(-1, -1), point(18, 77));
    }

    #[test]
    fn vertical_tangent_gives_infinity() {
        let curve = EllipticCurve { a: 1, b: 2 };
        let p = EllipticPoint::new(curve, Some((-1, 0))).unwrap();
        assert_eq!(p + p, EllipticPoint::new(curve, None).unwrap());
    }

    #[test]
    fn rejects_points_on_different_curves() {
        let other = EllipticCurve { a: 0, b: 7 };
        let p = EllipticPoint::new(other, None).unwrap();
        assert_matches!(
            point(-1, -1).checked_add(p),
            Err(EllipticCurveError::CurveMismatch { .. })
        );
    }
}
