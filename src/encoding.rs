use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

use crate::{
    elliptic_curve::EllipticPoint,
    error::EllipticCurveError,
    finite_field::FieldElement,
    secp256k1::{P, random_scalar, sqrt},
    u512::U512,
};

const BASE58_ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[derive(Clone, Copy)]
pub enum Network {
    Mainnet,
    Testnet,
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

    let prefix = if y & 1 == 0 { 0x02 } else { 0x03 };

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
pub fn parse_sec(sec: &[u8]) -> Result<EllipticPoint, EllipticCurveError> {
    // 04 + x + y (65 bytes), or 02/03 + x (33 bytes).
    if !matches!(
        (sec.first(), sec.len()),
        (Some(0x04), 65) | (Some(0x02 | 0x03), 33)
    ) {
        return Err(EllipticCurveError::InvalidSec);
    }

    let x = U512::from_be_bytes(&sec[1..33]).map_err(|_| EllipticCurveError::InvalidSec)?;

    if sec[0] == 0x04 {
        let y = U512::from_be_bytes(&sec[33..65]).map_err(|_| EllipticCurveError::InvalidSec)?;
        return EllipticPoint::secp256k1(Some((x, y)));
    }

    let seven = FieldElement::new(U512::from(7), P).expect("7 is below P");
    let w = sqrt(FieldElement::new(x, P)?.pow(3) + seven).num();

    let w_is_even = w & 1 == 0;
    let y = if w_is_even == (sec[0] == 0x02) {
        w
    } else {
        P - w
    };

    EllipticPoint::secp256k1(Some((x, y)))
}

pub fn encode_base58(bytes: &[u8]) -> String {
    let zeros = bytes.iter().take_while(|&&b| b == 0).count();

    let mut num = bytes.to_vec();
    let mut digits = vec![];
    while num.iter().any(|&b| b != 0) {
        let mut rem = 0;
        for byte in num.iter_mut() {
            let current = rem * 256 + *byte as u32;
            *byte = (current / 58) as u8;
            rem = current % 58;
        }
        digits.push(BASE58_ALPHABET[rem as usize] as char);
    }

    "1".repeat(zeros) + &digits.iter().rev().collect::<String>()
}

// The first 4 bytes of hash256 go at the end, so a typo in the text can be caught.
fn encode_base58_checksum(bytes: &[u8]) -> String {
    encode_base58(&[bytes, &hash256(bytes)[..4]].concat())
}

pub fn address(sec: &[u8], network: Network) -> String {
    let prefix = match network {
        Network::Mainnet => 0x00u8,
        Network::Testnet => 0x6fu8,
    };

    let hash160 = hash160(sec);

    let payload = [&[prefix], hash160.as_slice()].concat();

    encode_base58_checksum(&payload)
}

fn hash256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(Sha256::digest(data)).into()
}

fn hash160(data: &[u8]) -> [u8; 20] {
    Ripemd160::digest(Sha256::digest(data)).into()
}

pub fn wif_format(secret: U512, compressed: bool, network: Network) -> String {
    let prefix = match network {
        Network::Mainnet => 0x80u8,
        Network::Testnet => 0xefu8,
    };
    let suffix: &[u8] = if compressed { &[0x01] } else { &[] };

    let payload = [&[prefix], &secret.to_be_bytes()[32..], suffix].concat();

    encode_base58_checksum(&payload)
}

/// Generates and prints a fresh testnet address, public key, and private-key WIF.
pub fn generate_testnet_address() {
    // The private key is the random number itself, between 1 and N - 1.
    let private_key = random_scalar();
    let public_key = private_key * EllipticPoint::g();
    let sec = sec_compressed_serialization(public_key);
    let receiving_address = address(&sec, Network::Testnet);
    let private_key_wif = wif_format(private_key, true, Network::Testnet);
    let public_key_hex: String = sec.iter().map(|byte| format!("{byte:02x}")).collect();

    println!("private key: {private_key}");
    println!("Testnet receiving address (give this to the faucet): {receiving_address}");
    println!("Compressed public key (SEC): {public_key_hex}");
    println!("Testnet private key (WIF, keep private): {private_key_wif}");
    println!("Save the WIF before funding this address. Each run generates a new key.");
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::secp256k1::sign;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn public_key_to_sec_and_back() {
        // My public key: a point (x, y) on the curve.
        let public_key = U512::from(5000) * EllipticPoint::g();

        // Uncompressed SEC: 04, then x, then y, 32 bytes each.
        let uncompressed = sec_serialization(public_key);
        assert_eq!(
            hex(&uncompressed),
            concat!(
                "04",
                "ffe558e388852f0120e46af2d1b370f85854a8eb0841811ece0e3e03d282d57c",
                "315dc72890a4f10a1481c031b03b351b0dc79901ca18a00cf009dbdb157a1d10",
            )
        );

        // Compressed SEC keeps x and replaces y with its parity: 02 if even, 03 if odd.
        // This y ends in 0x10, so it's even.
        let compressed = sec_compressed_serialization(public_key);
        assert_eq!(compressed[0], 0x02);
        assert_eq!(compressed[1..], uncompressed[1..33]);

        // Both read back as the same point. For the compressed one, y is rebuilt
        // from y² = x³ + 7, and the parity picks which of the two roots it was.
        assert_eq!(parse_sec(&uncompressed).unwrap(), public_key);
        assert_eq!(parse_sec(&compressed).unwrap(), public_key);

        // Flip the parity and you get the other root, P - y: the mirror image
        // of my public key. A point plus its mirror image is infinity.
        let mut flipped = compressed.clone();
        flipped[0] = 0x03;
        let mirror = parse_sec(&flipped).unwrap();
        assert_eq!(public_key + mirror, EllipticPoint::secp256k1(None).unwrap());

        // Any other prefix, or the wrong length for the prefix, is rejected.
        flipped[0] = 0x07;
        assert_matches!(parse_sec(&flipped), Err(EllipticCurveError::InvalidSec));
        assert_matches!(
            parse_sec(&uncompressed[..33]),
            Err(EllipticCurveError::InvalidSec)
        );
    }

    #[test]
    fn der_integers_are_minimal_and_positive() {
        // 02, the length, then the number's bytes without leading zeros: 500 is 01 f4.
        assert_eq!(hex(&der_integer(U512::from(500))), "020201f4");

        // DER integers are signed, and a first byte of 80 or more reads as
        // negative, so it gets a 00 in front: 200 is c8.
        assert_eq!(hex(&der_integer(U512::from(200))), "020200c8");

        // Zero still takes one byte.
        assert_eq!(hex(&der_integer(U512::from(0))), "020100");
    }

    #[test]
    fn signature_to_der() {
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

        // 30, the length of the rest, then r and s as DER integers.
        // This s starts with 8c, so it gets the 00 and its length is 21.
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

        // That s is above N / 2, which our sign never returns: it replaces such
        // an s with N - s (low-s). So s's first byte is at most 7f, and s from
        // our own signatures never needs the 00.
        let z = U512([0, 0, 0, 0, 0, 0, 0x1f34052c1240ba76, 0xc23e0e15a9b7a223]);
        for secret in 1..=5 {
            let (r, s) = sign(U512::from(secret), z);
            let der = der_signature_serialization(r, s);
            let s_item = &der[4 + der[3] as usize..];
            assert!(s_item[1] <= 0x20, "s needed a 00 byte");
        }
    }

    #[test]
    fn base58_turns_bytes_into_text() {
        // The bytes are read as one big number and written in base 58. The alphabet
        // starts at 1, so the digit 0 is "1" and the digit 1 is "2": 58 is "21".
        assert_eq!(encode_base58(&[58]), "21");

        // Each leading zero byte becomes a "1". Otherwise 00 00 3a and 3a would
        // both come out as "21", and the zeros could never be recovered.
        assert_eq!(encode_base58(&[0, 0, 58]), "1121");

        // These 32 bytes become 44 characters: more than the raw bytes,
        // but fewer than the 64 digits of hex.
        let bytes = U512([
            0,
            0,
            0,
            0,
            0x7c076ff316692a3d,
            0x7eb3c3bb0f8b1488,
            0xcf72e1afcd929e29,
            0x307032997a838a3d,
        ])
        .to_be_bytes();
        assert_eq!(
            encode_base58(&bytes[32..]),
            "9MA8fRQrT4u8Zj8ZRd6MAiiyaxb2Y1CMpvVkHQu5hVM6"
        );

        // No 0, O, I or l: they're too easy to mix up.
        for lookalike in b"0OIl" {
            assert!(!BASE58_ALPHABET.contains(lookalike));
        }
    }

    #[test]
    fn address_from_public_key() {
        let public_key = U512::from(5002) * EllipticPoint::g();
        let uncompressed = sec_serialization(public_key);
        let compressed = sec_compressed_serialization(public_key);

        // 6f for testnet, hash160 of the SEC, then the checksum, all in Base58.
        assert_eq!(
            address(&uncompressed, Network::Testnet),
            "mmTPbXQFxboEtNRkwfh6K51jvdtHLxGeMA"
        );

        // Same key, but different bytes go into the hash, so the two SEC forms
        // give two different addresses.
        assert_ne!(
            address(&compressed, Network::Testnet),
            address(&uncompressed, Network::Testnet)
        );

        // The prefix shows up as the first character:
        // 1 for mainnet (00), m or n for testnet (6f).
        assert!(address(&compressed, Network::Mainnet).starts_with('1'));
        assert!(address(&compressed, Network::Testnet).starts_with(['m', 'n']));
    }

    #[test]
    fn wif_from_private_key() {
        let secret = U512::from(5003);

        // ef for testnet, the 32-byte secret, 01 because the key uses compressed
        // SEC, then the checksum, all in Base58. Nothing is hidden: anyone who
        // reads this string has the secret.
        assert_eq!(
            wif_format(secret, true, Network::Testnet),
            "cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN8rFTv2sfUK"
        );

        // The prefix and the 01 flag decide the first character, so you can
        // tell the network and the SEC form at a glance.
        let first = |compressed, network| wif_format(secret, compressed, network).chars().next();
        assert_eq!(first(false, Network::Mainnet), Some('5'));
        assert_eq!(first(false, Network::Testnet), Some('9'));
        assert!(matches!(first(true, Network::Mainnet), Some('K' | 'L')));
        assert_eq!(first(true, Network::Testnet), Some('c'));
    }
}
