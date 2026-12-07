use crate::{
    elliptic_curve::{EllipticCurve, EllipticPoint},
    error::EllipticCurveError,
    finite_field::FieldElement,
    u512::U512,
};
use rand::random;

pub const P: U512 = U512([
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

pub(crate) const GX: U512 = U512([
    0,
    0,
    0,
    0,
    0x79be667ef9dcbbac,
    0x55a06295ce870b07,
    0x029bfcdb2dce28d9,
    0x59f2815b16f81798,
]);

pub(crate) const GY: U512 = U512([
    0,
    0,
    0,
    0,
    0x483ada7726a3c465,
    0x5da4fbfc0e1108a8,
    0xfd17b448a6855419,
    0x9c47d08ffb10d4b8,
]);

impl EllipticPoint {
    pub fn secp256k1(coords: Option<(U512, U512)>) -> Result<Self, EllipticCurveError> {
        let curve = EllipticCurve {
            a: FieldElement::new(U512::from(0), P).expect("0 is below P"),
            b: FieldElement::new(U512::from(7), P).expect("7 is below P"),
        };

        let coords = match coords {
            Some((x, y)) => Some((FieldElement::new(x, P)?, FieldElement::new(y, P)?)),
            None => None,
        };

        Self::new(curve, coords)
    }

    pub fn g() -> Self {
        EllipticPoint::secp256k1(Some((GX, GY))).expect("G is on the curve")
    }
}

pub fn verify(public_key: EllipticPoint, z: U512, r: U512, s: U512) -> bool {
    let Ok(s) = FieldElement::new(s, N) else {
        return false;
    };
    let s_inv = s.pow(-1).num();

    let u = z * s_inv % N;
    let v = r * s_inv % N;
    let end_point = u * EllipticPoint::g() + v * public_key;

    end_point.coords().is_some_and(|(x, _y)| x.num() == r)
}

pub fn sign(secret: U512, z: U512) -> (U512, U512) {
    // A fresh random k for this signature only.
    let k = random_scalar();

    let r = (k * EllipticPoint::g()).coords().unwrap().0.num();
    let k_inv = FieldElement::new(k, N).unwrap().pow(-1).num();
    let mut s = (z + r * secret) % N * k_inv % N;

    if s + s > N {
        s = N - s
    }

    (r, s)
}

// A random number between 1 and N - 1, using all 256 bits.
fn random_scalar() -> U512 {
    loop {
        let [a, b, c, d] = random::<[u64; 4]>();
        let n = U512([0, 0, 0, 0, a, b, c, d]);
        if n > 0 && n < N {
            return n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_then_verify() {
        // My private key e: a random number between 1 and N - 1.
        let private_key = random_scalar();

        // My public key P = e·G.
        let public_key = private_key * EllipticPoint::g();

        // The message hash z. In real use: hash256 of the message's bytes.
        let z = U512([0, 0, 0, 0, 0, 0, 0x1f34052c1240ba76, 0xc23e0e15a9b7a223]);

        // Sign the message with the private key; (r, s) is the signature.
        // sign picks a fresh one-time k inside.
        let (r, s) = sign(private_key, z);

        // Anyone with P, z and (r, s) can check it, without knowing e.
        assert!(verify(public_key, z, r, s));

        // ...but only for this exact message...
        assert!(!verify(public_key, z + U512::from(1), r, s));

        // ...and this exact public key. G itself is the public key of the secret 1.
        assert!(!verify(EllipticPoint::g(), z, r, s));
    }

    #[test]
    fn verify_rejects_s_out_of_range() {
        assert!(!verify(EllipticPoint::g(), U512::from(1), U512::from(1), N));
    }

    #[test]
    fn n_times_g_is_infinity() {
        assert_eq!(
            N * EllipticPoint::g(),
            EllipticPoint::secp256k1(None).unwrap()
        );
    }
}
