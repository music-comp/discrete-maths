//! CDC independent check of the two actual TL14 callers; source pins in review.md.
#[allow(dead_code)]
#[path = "logarithmic.rs"]
mod logarithmic;

use logarithmic::{LogarithmicError, PeriodicGrid};
use music_comp_discrete_maths::{
    finite::CyclicSet,
    traversal::{PeriodicScale, ScaleError},
};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let set = CyclicSet::new(12, [0, 2, 7, 9])?;
    let scale = PeriodicScale::new(&set, 0)?;
    let grid = PeriodicGrid::new(100.0, 2.0, &[1.0, 1.25, 1.5, 1.75])?;
    for (index, period, degree, exact, realised) in [
        (-4_i32, -1, 0, -12, 50.0),
        (-1, -1, 3, -3, 87.5),
        (0, 0, 0, 0, 100.0),
        (3, 0, 3, 9, 175.0),
        (4, 1, 0, 12, 200.0),
    ] {
        assert_eq!(
            (index.div_euclid(4_i32), index.rem_euclid(4)),
            (period, degree)
        );
        let exact_move = scale.shift(0, i64::from(index))?;
        assert_eq!(
            (exact_move.coordinate, exact_move.carry),
            (exact, i128::from(period))
        );
        assert_eq!(grid.value(index)?, realised);
        let nearest = grid.nearest(realised)?;
        assert_eq!(
            (nearest.index(), nearest.period_index(), nearest.degree()),
            (index, period, degree as usize)
        );
        assert_eq!(nearest.log2_error(), 0.0);
    }
    // Exact origin alignment and relative carry do not equal D3's absolute period.
    let source = PeriodicScale::new(&set, 2)?;
    let target = PeriodicScale::new(&set, 14)?;
    let moved = source.map_to(target, -3, 0)?;
    assert_eq!((moved.coordinate, moved.carry), (9, 1));
    let seam = scale.shift(-3, 1)?;
    assert_eq!((seam.coordinate, seam.carry), (0, 1));
    assert_eq!(grid.nearest(100.0)?.period_index(), 0);
    assert_eq!(scale.shift(1, 0), Err(ScaleError::NonMember(1)));
    assert!(matches!(
        PeriodicScale::new(&set, 1),
        Err(ScaleError::InvalidOrigin(1))
    ));
    let empty = CyclicSet::new(12, [])?;
    assert!(matches!(
        PeriodicScale::new(&empty, 0),
        Err(ScaleError::Empty)
    ));
    let full = CyclicSet::new(4, [0, 1, 2, 3])?;
    let all = PeriodicScale::new(&full, 0)?;
    for boundary in [i64::MIN, i64::MAX] {
        assert_eq!(all.shift(boundary, 0)?.coordinate, boundary);
        let q = boundary.div_euclid(4);
        let r = boundary.rem_euclid(4);
        assert_eq!(i128::from(q) * 4 + i128::from(r), i128::from(boundary));
    }
    assert_eq!(all.shift(i64::MAX, 1), Err(ScaleError::Overflow));
    assert_eq!(all.shift(i64::MIN, -1), Err(ScaleError::Overflow));
    assert!(matches!(
        grid.value(i32::MIN),
        Err(LogarithmicError::UnrepresentableValue)
    ));
    assert!(matches!(
        grid.value(i32::MAX),
        Err(LogarithmicError::UnrepresentableValue)
    ));
    let compressed = PeriodicGrid::new(1.0, f64::from_bits(1.0_f64.to_bits() + 1), &[1.0])?;
    for index in [i32::MIN, i32::MAX] {
        assert!(compressed.value(index)?.is_normal());
    }
    assert!(matches!(
        PeriodicGrid::new(100.0, 2.0, &[]),
        Err(LogarithmicError::InvalidRatios)
    ));
    assert!(matches!(
        PeriodicGrid::new(100.0, 1.0, &[1.0]),
        Err(LogarithmicError::InvalidPeriod)
    ));
    assert_eq!(grid.nearest(0.0), Err(LogarithmicError::InvalidQuantity));
    println!(
        "TL14: five literal seams, exact origins/relative carry, endpoint reconstruction and distinct invalid/range domains pass."
    );
    Ok(())
}
