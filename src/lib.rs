#![expect(
    clippy::result_large_err,
    reason = "values are built from U512, so each Ok type is as large as its error; boxing the errors wouldn't shrink the Results"
)]

pub mod elliptic_curve;
pub mod encoding;
pub mod error;
pub mod finite_field;
pub mod secp256k1;
pub mod u512;
