use music_comp_discrete_maths::cyclic::{cyclic_gaps, points_from_gaps, translate_with_carry};
use std::error::Error;
fn main() -> Result<(), Box<dyn Error>> {
    let points = [0, 2, 7, 9];
    let gaps = cyclic_gaps(12, &points)?;
    assert_eq!(gaps, [2, 5, 2, 3]);
    assert_eq!(points_from_gaps(12, 0, &gaps)?, points);
    assert_eq!(translate_with_carry(12, 9, 3)?, (1, 0));
    assert_eq!(translate_with_carry(12, 0, -3)?, (-1, 9));
    assert!(cyclic_gaps(12, &[0, 2, 2, 9]).is_err());
    assert!(points_from_gaps(12, 0, &[2, 5, 2, 4]).is_err());
    println!("pulses {points:?} gaps {gaps:?} carry +/-1 and both invalid inputs checked");
    Ok(())
}
