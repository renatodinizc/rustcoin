# rustcoin

A toy Bitcoin implementation in Rust, built from scratch to learn how Bitcoin works under the hood. Work in progress.

So far it covers the cryptography Bitcoin is built on, and how its keys and signatures are written down:

- finite field arithmetic
- elliptic curves and point arithmetic
- secp256k1, Bitcoin's curve, with ECDSA signing and verification
- serialization: SEC public keys, DER signatures, Base58, addresses and WIF

## Design

The code is layered, and each module builds only on the one below it:

| Module | What it does |
|---|---|
| `u512` | A hand-written 512-bit unsigned integer |
| `finite_field` | `FieldElement`: numbers modulo a prime, with +, −, ×, ÷ and powers |
| `elliptic_curve` | `EllipticCurve` and `EllipticPoint`: point addition and scalar multiplication (double-and-add) |
| `secp256k1` | Bitcoin's curve parameters, plus ECDSA `sign` and `verify` with low-s signatures |
| `encoding` | Keys and signatures as bytes and text: SEC (and parsing it back), DER, Base58, addresses and WIF. Hashing uses the `sha2` and `ripemd` crates |

A few choices worth knowing:

- **No big-integer crate.** `U512` implements only what the layers above it need, so all the arithmetic stays visible. It's 512 bits because multiplying two 256-bit numbers needs up to 512 bits before reducing modulo the prime. Like Rust's built-in integers in debug builds, it panics on overflow instead of wrapping.
- **Constructors validate.** A `FieldElement` is always below its prime, and an `EllipticPoint` is always on its curve.
- **Two ways to fail.** `checked_add`, `checked_div` and friends return a `Result`, while the operators (`+`, `/`, ...) panic on misuse, such as mixing elements of different fields.
- **Optimized dev builds.** `U512` divides one bit at a time, which is slow without optimizations, so the dev profile uses `opt-level = 3`.

## Notes

[notes/elliptic-curve-cryptography.md](notes/elliptic-curve-cryptography.md) explains the ideas behind the code in plain language: finite fields, elliptic curves, keys and signatures.

[notes/serialization.md](notes/serialization.md) explains in plain language why keys and signatures are written in specific formats: SEC, DER, Base58, addresses and WIF.

## Disclaimer

This is a learning project. The code isn't constant-time, hasn't been audited, and should never be used with real keys or real funds.
