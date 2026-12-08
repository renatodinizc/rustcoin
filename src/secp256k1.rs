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

/// DER is a general-purpose format, not something made for Bitcoin.
/// Every piece of data in it is written as three parts:
///
/// ```text
/// [tag] [length] [content]
/// ```
///
/// - tag: one byte saying what kind of thing follows
/// - length: how many content bytes follow
/// - content: the bytes themselves
///
/// A signature uses two tags:
/// - 0x02 means INTEGER. The book calls it a "marker byte".
/// - 0x30 means SEQUENCE: a container whose content is other tag-length-content items.
///
/// So a signature is a sequence holding two integers:
///
/// ```text
/// 30 [len]  02 [len] <r bytes>  02 [len] <s bytes>
///           └──── r item ────┘  └──── s item ────┘
///           └────────── sequence content ────────┘
/// ```
pub fn der_signature_serialization(r: U512, s: U512) -> Vec<u8> {
    let body = [der_integer(r), der_integer(s)].concat();

    [&[0x30, body.len() as u8], body.as_slice()].concat()
}

fn der_integer(n: U512) -> Vec<u8> {
    // DER requires the shortest possible encoding.
    // So 00 00 01 f4 has to be written as 01 f4.
    let mut digits: Vec<u8> = n
        .to_be_bytes()
        .into_iter()
        .skip_while(|&b| b == 0)
        .collect();

    // A leading 1 bit would read as negative, and zero needs one 00 byte.
    if digits.is_empty() || digits[0] >= 0x80 {
        digits.insert(0, 0x00);
    }

    [&[0x02, digits.len() as u8], digits.as_slice()].concat()
}

pub fn sec_compressed_serialization(public_key: EllipticPoint) -> Vec<u8> {
    let (x, y) = public_key
        .coords()
        .map(|(x, y)| (x.num(), y.num()))
        .expect("public key is never infinity");

    let prefix = if y % U512::from(2) == 0 { 0x02 } else { 0x03 };

    [&[prefix], &x.to_be_bytes()[32..]].concat()
}

pub fn sec_serialization(public_key: EllipticPoint) -> Vec<u8> {
    let (x, y) = public_key
        .coords()
        .map(|(x, y)| (x.num(), y.num()))
        .expect("public key is never infinity");

    [&[0x04], &x.to_be_bytes()[32..], &y.to_be_bytes()[32..]].concat()
}

// Compressed SEC drops y because the curve equation can rebuild it,
// and the parity bit settles the one ambiguity the square root leaves.
pub fn uncompress_sec(sec: &[u8]) -> Result<EllipticPoint, EllipticCurveError> {
    let x = U512::from_be_bytes(&sec[1..33]);

    if sec[0] == 0x04 {
        let y = U512::from_be_bytes(&sec[33..65]);
        return EllipticPoint::secp256k1(Some((x, y)));
    }

    let seven = FieldElement::new(U512::from(7), P).expect("7 is below P");
    let w = sqrt(FieldElement::new(x, P)?.pow(3) + seven).num();

    let w_is_even = w % U512::from(2) == 0;
    let y = if w_is_even == (sec[0] == 0x02) {
        w
    } else {
        P - w
    };

    EllipticPoint::secp256k1(Some((x, y)))
}

fn sqrt(v: FieldElement) -> FieldElement {
    let mut exp = P + U512::from(1);
    exp >>= 2; //bitwise op equivalent to divide by 4

    let mut result = FieldElement::new(U512::from(1), P).expect("1 is below P");
    let mut base = v;

    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base;
        }
        base = base * base;
        exp >>= 1;
    }

    result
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

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn chapter_4_exercise_1_uncompressed_sec() {
        let sec = |secret: U512| hex(&sec_serialization(secret * EllipticPoint::g()));
        let n = U512::from(2018);

        // 04, then x, then y.
        assert_eq!(
            sec(U512::from(5000)),
            concat!(
                "04",
                "ffe558e388852f0120e46af2d1b370f85854a8eb0841811ece0e3e03d282d57c",
                "315dc72890a4f10a1481c031b03b351b0dc79901ca18a00cf009dbdb157a1d10",
            )
        );
        assert_eq!(
            sec(n * n * n * n * n),
            concat!(
                "04",
                "027f3da1918455e03c46f659266a1bb5204e959db7364d2f473bdf8f0a13cc9d",
                "ff87647fd023c13b4a4994f17691895806e1b40b57f4fd22581a4f46851f3b06",
            )
        );
        assert_eq!(
            sec(U512([0, 0, 0, 0, 0, 0, 0, 0xdeadbeef12345])),
            concat!(
                "04",
                "d90cd625ee87dd38656dd95cf79f65f60f7273b67d3096e68bd81e4f5342691f",
                "842efa762fd59961d0e99803c61edba8b3e3f7dc3a341836f97733aebf987121",
            )
        );
    }

    #[test]
    fn chapter_4_exercise_2_compressed_sec() {
        let sec = |secret: U512| hex(&sec_compressed_serialization(secret * EllipticPoint::g()));
        let n = U512::from(2019);

        // 02 (y even) or 03 (y odd), then x.
        assert_eq!(
            sec(U512::from(5001)),
            concat!(
                "03",
                "57a4f368868a8a6d572991e484e664810ff14c05c0fa023275251151fe0e53d1",
            )
        );
        assert_eq!(
            sec(n * n * n * n * n),
            concat!(
                "02",
                "933ec2d2b111b92737ec12f1c5d20f3233a0ad21cd8b36d0bca7a0cfa5cb8701",
            )
        );
        assert_eq!(
            sec(U512([0, 0, 0, 0, 0, 0, 0, 0xdeadbeef54321])),
            concat!(
                "02",
                "96be5b1292f6c856b3c5654e886fc13511462059089cdf9c479623bfcbe77690",
            )
        );
    }

    #[test]
    fn chapter_4_exercise_3_der_signature() {
        let r = U512([
            0,
            0,
            0,
            0,
            0x37206a0610995c58,
            0x074999cb9767b87a,
            0xf4c4978db68c06e8,
            0xe6e81d282047a7c6,
        ]);
        let s = U512([
            0,
            0,
            0,
            0,
            0x8ca63759c1157ebe,
            0xaec0d03cecca119f,
            0xc9a75bf8e6d0fa65,
            0xc841c8e2738cdaec,
        ]);

        // s starts with 8c (>= 0x80), so it gets a 00 and its length is 0x21.
        assert_eq!(
            hex(&der_signature_serialization(r, s)),
            concat!(
                "3045",
                "0220",
                "37206a0610995c58074999cb9767b87af4c4978db68c06e8e6e81d282047a7c6",
                "022100",
                "8ca63759c1157ebeaec0d03cecca119fc9a75bf8e6d0fa65c841c8e2738cdaec",
            )
        );
    }
}
