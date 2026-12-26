//! Supplemental external consumer of error messages and source chains.
use music_comp_discrete_maths::{
    cyclic::CycleError,
    geometry::{align, lift_steps, representative, GeometryError},
    traversal::Direction,
};
use std::error::Error;

fn main() {
    let initial = lift_steps(0, [0], Direction::Forward, 0..=127, 0).unwrap_err();
    assert_eq!(initial.step, 0);
    let geometry = initial.source().unwrap();
    assert_eq!(
        geometry.downcast_ref::<GeometryError>(),
        Some(&initial.error)
    );
    let cause = geometry.source().unwrap();
    assert_eq!(
        cause.downcast_ref::<CycleError>(),
        Some(&CycleError::ZeroPeriod)
    );
    assert_eq!(geometry.to_string(), cause.to_string());
    assert_eq!(initial.to_string(), format!("lift state 0: {cause}"));

    // A huge suffix must not be evaluated or preallocated on failure.
    let high = lift_steps(
        12,
        [96, 103, 110, 117],
        Direction::Forward,
        0..=127,
        usize::MAX,
    )
    .unwrap_err();
    assert_eq!(high.step, 4);
    assert_eq!(
        high.to_string(),
        "lift state 4: coordinate 129 at index 3 is outside bounds"
    );
    for (error, expected) in [
        (high.error, "coordinate 129 at index 3 is outside bounds"),
        (
            representative(12, [], 0).unwrap_err(),
            "an anchor requires a nonempty tuple",
        ),
        (
            align([1], 2, 0, 0..=1).unwrap_err(),
            "anchor 2 is outside tuple of length 1",
        ),
        (
            align([1], 0, 0, std::ops::RangeInclusive::new(2, 1)).unwrap_err(),
            "bounds are reversed",
        ),
    ] {
        assert_eq!(error.to_string(), expected);
        assert!(error.source().is_none());
    }
    println!("All geometry errors and both levels of the source chain passed.");
}
