use rustcoin::error::MyError;
use rustcoin::finite_field::FieldElement;

fn main() -> Result<(), MyError> {
    let a = FieldElement::new(7, 13)?;
    let b = FieldElement::new(6, 13)?;
    println!("{}", a == b);
    println!("{}", -7 % 3);

    println!("a + b = {:?}", a + b);
    println!("a - b = {:?}", a - b);
    println!("a * b = {:?}", a * b);
    println!("a.pow(7) = {:?}", a.pow(7));

    Ok(())
}
