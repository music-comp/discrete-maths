use music_comp_discrete_maths::sequence::{PrefixError, exclusive_prefix_sums};
use std::collections::BTreeSet;

#[test]
fn literal_prefixes_and_boundaries() {
    let max = u32::MAX;
    let cases: &[(&[u32], &[u32])] = &[
        (&[], &[]),
        (&[max], &[0]),
        (&[0, 0, 0], &[0, 0, 0]),
        (&[2, 2, 1, 2, 2, 2, 1], &[0, 2, 4, 5, 7, 9, 11]),
        (&[3, 0, 6, 4], &[0, 3, 3, 9]),
        (&[max, 0, 1], &[0, max, max]),
        (&[max, 1], &[0, max]),
    ];
    for &(steps, expected) in cases {
        let original = steps.to_vec();
        assert_eq!(exclusive_prefix_sums(steps).unwrap(), expected);
        assert_eq!(exclusive_prefix_sums(steps).unwrap(), expected);
        assert_eq!(steps, original);
    }
    for (steps, index) in [
        (vec![max, 1, 0], 2),
        (vec![1, max, 0], 2),
        (vec![0, max - 1, 1, 1, 0], 4),
    ] {
        let error = exclusive_prefix_sums(&steps).unwrap_err();
        assert_eq!(error, PrefixError::Overflow { index });
        match error {
            PrefixError::Overflow { index: actual } => assert_eq!(actual, index),
            _ => panic!("unexpected error variant"),
        }
        let _: &dyn std::error::Error = &error;
        assert!(error.to_string().contains(&index.to_string()));
    }
}

#[test]
fn finite_words_match_independent_wide_sums() {
    let mut count = 0;
    for len in 0..=6 {
        for encoded in 0..4_usize.pow(len as u32) {
            let steps: Vec<u32> = (0..len)
                .map(|position| ((encoded >> (2 * position)) & 3) as u32)
                .collect();
            let starts = exclusive_prefix_sums(&steps).unwrap();
            assert_eq!(starts.len(), steps.len());
            for (index, &start) in starts.iter().enumerate() {
                let expected: u64 = steps[..index].iter().map(|&step| u64::from(step)).sum();
                assert_eq!(u64::from(start), expected);
            }
            count += 1;
        }
    }
    assert_eq!(count, 5461);
}

#[test]
fn standard_rotations_respect_repetition_and_empty_input() {
    fn rotations(steps: &[u32]) -> BTreeSet<Vec<u32>> {
        let mut words = BTreeSet::new();
        if !steps.is_empty() {
            for n in 0..steps.len() {
                let mut rotated = steps.to_vec();
                rotated.rotate_left(n % steps.len());
                words.insert(rotated);
            }
        }
        words
    }
    assert_eq!(rotations(&[2, 4, 2, 4]).len(), 2);
    assert_eq!(rotations(&[3, 3, 3, 3]).len(), 1);
    assert!(rotations(&[]).is_empty());
}
