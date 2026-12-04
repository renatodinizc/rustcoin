#[derive(Debug)]
pub enum MyError {
    NumOutOfRange { num: u32, prime: u32 },
    PrimeMismatch { left: u32, right: u32 },
    DivisionByZero,
}
