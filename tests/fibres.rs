use music_comp_discrete_maths::{
    fibre::{FibreError, Projection, Torsor},
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::{PeriodicScale, uniform_shift},
};

fn words(alphabet: usize, length: usize) -> Vec<Vec<usize>> {
    if length == 0 {
        return vec![vec![]];
    }
    let prefixes = words(alphabet, length - 1);
    prefixes
        .into_iter()
        .flat_map(|prefix| {
            (0..alphabet).map(move |letter| {
                let mut word = prefix.clone();
                word.push(letter);
                word
            })
        })
        .collect()
}

#[test]
fn enumerate_projections_and_sections() {
    for bases in 0..=4 {
        for count in 0..=5 {
            for images in words(bases, count) {
                let projection = Projection::new(bases, images.clone()).unwrap();
                assert_eq!(projection.state_count(), count);
                assert_eq!(projection.base_count(), bases);
                for (state, &base) in images.iter().enumerate() {
                    assert_eq!(projection.project(state), Ok(base));
                }
                assert!(matches!(
                    projection.project(count),
                    Err(FibreError::InvalidState { .. })
                ));
                assert!(matches!(
                    projection.fibre(bases),
                    Err(FibreError::InvalidBase { .. })
                ));
                let fibres: Vec<Vec<usize>> = (0..bases)
                    .map(|b| (0..count).filter(|&s| images[s] == b).collect())
                    .collect();
                for (base, expected) in fibres.iter().enumerate() {
                    assert_eq!(projection.fibre(base).unwrap(), expected);
                }
                if let Some(base) = fibres.iter().position(Vec::is_empty) {
                    assert!(
                        matches!(projection.first_section(), Err(FibreError::EmptyFibre { base: b }) if b == base)
                    );
                } else {
                    let section = projection.first_section().unwrap();
                    assert_eq!(
                        section.states(),
                        fibres.iter().map(|f| f[0]).collect::<Vec<_>>()
                    );
                    assert!(std::ptr::eq(section.projection(), &projection));
                }
                for candidate in words(count, bases) {
                    let valid = candidate.iter().enumerate().all(|(b, &s)| images[s] == b);
                    match projection.section(&candidate) {
                        Ok(section) => {
                            assert!(valid);
                            assert_eq!(section.states(), candidate);
                            for (b, &s) in section.states().iter().enumerate() {
                                assert_eq!(projection.project(s), Ok(b));
                            }
                        }
                        Err(_) => assert!(!valid),
                    }
                }
            }
        }
    }
}

#[test]
fn projection_and_section_boundaries() {
    assert!(matches!(
        Projection::new(0, vec![0]),
        Err(FibreError::InvalidImage {
            state: 0,
            image: 0,
            base_count: 0
        })
    ));
    assert!(matches!(
        Projection::new(2, vec![1, 2, 3]),
        Err(FibreError::InvalidImage {
            state: 1,
            image: 2,
            base_count: 2
        })
    ));
    let huge = Projection::new(usize::MAX, vec![usize::MAX - 1, 0, 0, 3]).unwrap();
    assert_eq!(huge.fibre(0).unwrap(), [1, 2]);
    assert_eq!(huge.fibre(1).unwrap(), []);
    assert_eq!(huge.fibre(usize::MAX - 1).unwrap(), [0]);
    assert!(matches!(
        huge.first_section(),
        Err(FibreError::EmptyFibre { base: 1 })
    ));
    let empty = Projection::new(0, vec![]).unwrap();
    assert_eq!(empty.section(&[]).unwrap().states(), []);
    assert_eq!(empty.first_section().unwrap().states(), []);
    let p = Projection::new(2, vec![1, 0, 1, 0]).unwrap();
    assert_eq!(p.section(&[1, 0]).unwrap().states(), [1, 0]);
    assert_eq!(p.section(&[3, 2]).unwrap().states(), [3, 2]);
    assert!(matches!(
        p.section(&[1]),
        Err(FibreError::SectionLength {
            expected: 2,
            actual: 1
        })
    ));
    assert!(matches!(
        p.section(&[9, 0]),
        Err(FibreError::InvalidState { state: 9, .. })
    ));
    assert!(matches!(
        p.section(&[0, 9]),
        Err(FibreError::WrongFibre {
            state: 0,
            expected: 0,
            actual: 1
        })
    ));
}

fn cycle(n: usize) -> Permutation {
    Permutation::new((0..n).map(|i| (i + 1) % n).collect()).unwrap()
}

fn cyclic_action(n: usize) -> FiniteAction {
    let group = PermutationGroup::new(n, &[cycle(n)], n).unwrap();
    FiniteAction::new(&group, n, Clone::clone).unwrap()
}

#[test]
fn admission_and_errors() {
    let p = Projection::new(3, vec![0, 1, 0, 1, 0]).unwrap();
    let action = cyclic_action(3);
    assert!(matches!(
        Torsor::new(&p, 3, &action),
        Err(FibreError::InvalidBase { .. })
    ));
    assert!(matches!(
        Torsor::new(&p, 2, &action),
        Err(FibreError::EmptyFibre { base: 2 })
    ));
    assert!(matches!(
        Torsor::new(&p, 1, &action),
        Err(FibreError::ActionSize {
            fibre_size: 2,
            action_size: 3
        })
    ));
    let trivial = PermutationGroup::new(0, &[], 1).unwrap();
    let fixed = FiniteAction::new(&trivial, 3, |_| Permutation::identity(3)).unwrap();
    assert!(matches!(
        Torsor::new(&p, 0, &fixed),
        Err(FibreError::NotTransitive {
            orbit_size: 1,
            fibre_size: 3
        })
    ));
    // C4 acting on two points through its quotient C2 is transitive but not free.
    let group = PermutationGroup::new(4, &[cycle(4)], 4).unwrap();
    let nonfaithful = FiniteAction::new(&group, 2, |g| {
        let k = g.images()[0] % 2;
        Permutation::new(vec![k, 1 - k]).unwrap()
    })
    .unwrap();
    assert_eq!(nonfaithful.image_size(), 2);
    assert!(matches!(
        Torsor::new(&p, 1, &nonfaithful),
        Err(FibreError::NotFree {
            group_order: 4,
            fibre_size: 2
        })
    ));
    let singleton = Projection::new(1, vec![0]).unwrap();
    let one = cyclic_action(1);
    let t = Torsor::new(&singleton, 0, &one).unwrap();
    assert_eq!(t.relative(0, 0).unwrap(), &Permutation::identity(1));
    assert_eq!(t.apply(0, t.relative(0, 0).unwrap()), Ok(0));
    let t = Torsor::new(&p, 0, &action).unwrap();
    assert_eq!(t.states(), [0, 2, 4]);
    assert!(matches!(
        t.relative(1, 0),
        Err(FibreError::OutsideFibre { state: 1 })
    ));
    assert!(matches!(
        t.relative(0, 99),
        Err(FibreError::OutsideFibre { state: 99 })
    ));
    let foreign = Permutation::new(vec![1, 0, 2]).unwrap();
    assert!(matches!(
        t.apply(0, &foreign),
        Err(FibreError::ForeignElement {
            degree: 3,
            group_degree: 3
        })
    ));
    assert!(matches!(
        t.apply(0, &Permutation::identity(2)),
        Err(FibreError::ForeignElement {
            degree: 2,
            group_degree: 3
        })
    ));
    assert!(matches!(
        t.apply(1, &foreign),
        Err(FibreError::OutsideFibre { state: 1 })
    ));
}

#[test]
fn noncommuting_regular_action_and_origins() {
    let generators = [
        Permutation::new(vec![1, 0, 2]).unwrap(),
        Permutation::new(vec![1, 2, 0]).unwrap(),
    ];
    let group = PermutationGroup::new(3, &generators, 6).unwrap();
    let elements = group.elements();
    assert_eq!(elements.len(), 6);
    let action = FiniteAction::new(&group, 6, |g| {
        Permutation::new(
            elements
                .iter()
                .map(|h| {
                    let gh = g.compose(h).unwrap();
                    elements.iter().position(|e| *e == gh).unwrap()
                })
                .collect(),
        )
        .unwrap()
    })
    .unwrap();
    let p = Projection::new(2, (0..12).map(|i| i % 2).collect()).unwrap();
    let t = Torsor::new(&p, 1, &action).unwrap();
    let ids = [1, 3, 5, 7, 9, 11];
    assert_eq!(t.states(), ids);
    for &origin in &ids {
        for &x in &ids {
            let coordinate = t.relative(origin, x).unwrap();
            assert_eq!(t.apply(origin, coordinate), Ok(x));
            for &y in &ids {
                let xy = t.relative(x, y).unwrap();
                assert_eq!(t.apply(x, xy), Ok(y));
                assert_eq!(
                    xy.compose(coordinate).unwrap(),
                    *t.relative(origin, y).unwrap()
                );
            }
        }
    }
    let mut found_order_trap = false;
    for &x in &ids {
        for &y in &ids {
            for &z in &ids {
                let a = t.relative(x, y).unwrap();
                let b = t.relative(y, z).unwrap();
                let c = t.relative(x, z).unwrap();
                if a.compose(b).unwrap() != *c {
                    assert_eq!(b.compose(a).unwrap(), *c);
                    found_order_trap = true;
                }
            }
        }
    }
    assert!(found_order_trap);
    let first = p.first_section().unwrap();
    assert_eq!(first.states(), [0, 1]);
    assert_eq!(
        t.apply(first.states()[1], t.relative(first.states()[1], 9).unwrap()),
        Ok(9)
    );
}

fn normalize(mut voices: [i64; 4]) -> [i64; 4] {
    let octave = voices[0].div_euclid(12) * 12;
    for voice in &mut voices {
        *voice -= octave;
    }
    voices
}

fn cycle_voices(scale: PeriodicScale<'_>, seed: [i64; 4]) -> Vec<[i64; 4]> {
    let mut result = Vec::new();
    let mut voices = seed;
    for _ in 0..4 {
        result.push(normalize(voices));
        voices = voices.map(|v| scale.shift(v, 1).unwrap().coordinate);
    }
    assert_eq!(normalize(voices), normalize(seed));
    assert_eq!(uniform_shift(&seed, &voices), Some(12));
    result
}

fn coordinates(moves: Vec<music_comp_discrete_maths::traversal::RegisteredMove>) -> [i64; 4] {
    moves
        .into_iter()
        .map(|m| m.coordinate)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

#[test]
fn four_returns_families_and_common_octaves() {
    let a = CyclicSet::new(12, [0, 2, 7, 9]).unwrap();
    let b = CyclicSet::new(12, [0, 5, 8, 11]).unwrap();
    let source = PeriodicScale::new(&a, 48).unwrap();
    let target = PeriodicScale::new(&b, 47).unwrap();
    let at_c = PeriodicScale::new(&b, 48).unwrap();
    let opening = [48, 55, 62, 69];
    let opening_quintal = cycle_voices(source, opening);
    let opening_quartal = cycle_voices(source, [45, 50, 55, 60]);
    for x in &opening_quintal {
        for y in &opening_quartal {
            assert!(!uniform_shift(x, y).is_some_and(|d| d % 12 == 0));
        }
    }
    let down = coordinates(source.map_voices(target, &opening, 0, None).unwrap());
    let up = coordinates(source.map_voices(at_c, &opening, 0, None).unwrap());
    assert_eq!(down, [47, 53, 60, 68]);
    assert_eq!(up, [48, 56, 65, 71]);
    let moved = down.map(|v| target.shift(v, 1).unwrap().coordinate);
    assert_eq!(moved, up);
    assert_eq!(uniform_shift(&down, &down.map(|v| v + 12)), Some(12));
    let mut independent = down;
    independent[1] += 12;
    assert_eq!(uniform_shift(&down, &independent), None);
    let quartal = coordinates(
        source
            .map_voices(target, &[45, 50, 55, 60], 0, None)
            .unwrap(),
    );
    assert_eq!(quartal, [44, 48, 53, 59]);
    let quintal = cycle_voices(target, down);
    let fourths = cycle_voices(target, quartal);
    assert_eq!(quintal[1], normalize(up));
    for family in [&quintal, &fourths] {
        for i in 0..4 {
            for j in 0..4 {
                assert_eq!(
                    uniform_shift(&family[i], &family[j]).is_some_and(|d| d % 12 == 0),
                    i == j
                );
            }
        }
    }
    for x in &quintal {
        for y in &fourths {
            assert!(!uniform_shift(x, y).is_some_and(|d| d % 12 == 0));
        }
    }
    // The client selects two families above the same pitch-class base.
    let p = Projection::new(1, vec![0; 8]).unwrap();
    let group = PermutationGroup::new(4, &[cycle(4)], 4).unwrap();
    let action = FiniteAction::new(&group, 8, |g| {
        let k = g.images()[0];
        Permutation::new((0..8).map(|i| (i / 4) * 4 + (i + k) % 4).collect()).unwrap()
    })
    .unwrap();
    assert!(matches!(
        Torsor::new(&p, 0, &action),
        Err(FibreError::NotTransitive {
            orbit_size: 4,
            fibre_size: 8
        })
    ));
    let p = Projection::new(2, vec![0, 0, 0, 0, 1, 1, 1, 1]).unwrap();
    let regular = cyclic_action(4);
    let t = Torsor::new(&p, 0, &regular).unwrap();
    let step = t.relative(0, 1).unwrap();
    assert_eq!(t.apply(0, step), Ok(1));
    assert_eq!(t.relative(1, 2).unwrap(), step);
}
