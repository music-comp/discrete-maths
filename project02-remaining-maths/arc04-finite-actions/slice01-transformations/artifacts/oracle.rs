use music_comp_discrete_maths::cyclic::{centred_distance, CycleError, HalfTurn};
use music_comp_discrete_maths::finite::{try_chain, OrbitIndex};
use music_comp_mt::chord::{Chord, Number, Quality};
use music_comp_mt::neo_riemannian::{self as nr, NROperation};
use music_comp_mt::note::{NoteLetter, Pitch};
use music_comp_mt::oth::OthSymbol;
use music_comp_mt::quartal::QuartalOrbit;
use music_comp_mt::quintal::{self as q, BaseSpace, Orbit, PcChord, PcStack, StackKind};
use std::collections::{BTreeMap, BTreeSet};

fn expected_distance(period: u32, from: u32, to: u32, positive: bool) -> i64 {
    let direct = i64::from(to) - i64::from(from);
    let p = i64::from(period);
    let minimum = [direct - p, direct, direct + p]
        .into_iter()
        .map(i64::abs)
        .min()
        .unwrap();
    [direct - p, direct, direct + p]
        .into_iter()
        .filter(|v| v.abs() == minimum)
        .reduce(|a, b| if positive { a.max(b) } else { a.min(b) })
        .unwrap()
}

fn distances() {
    let mut checks = 0;
    for p in 1..=64 {
        for from in 0..p {
            for to in 0..p {
                for (positive, tie) in [(false, HalfTurn::Negative), (true, HalfTurn::Positive)] {
                    let d = centred_distance(p, from, to, tie).unwrap();
                    assert_eq!(
                        d,
                        expected_distance(p, from, to, positive),
                        "{p} {from} {to}"
                    );
                    assert_eq!(
                        (i64::from(from) + d).rem_euclid(i64::from(p)),
                        i64::from(to)
                    );
                    checks += 1;
                }
            }
        }
    }
    for p in [2_147_483_647, 2_147_483_648, u32::MAX - 1, u32::MAX] {
        for from in [0, 1, p / 2, p - 2, p - 1] {
            for to in [0, 1, p / 2, p - 2, p - 1] {
                for (positive, tie) in [(false, HalfTurn::Negative), (true, HalfTurn::Positive)] {
                    assert_eq!(
                        centred_distance(p, from, to, tie).unwrap(),
                        expected_distance(p, from, to, positive)
                    );
                    checks += 1;
                }
            }
        }
    }
    for tie in [HalfTurn::Negative, HalfTurn::Positive] {
        assert_eq!(
            centred_distance(0, u32::MAX, u32::MAX, tie),
            Err(CycleError::ZeroPeriod)
        );
        assert_eq!(
            centred_distance(12, 12, 13, tie),
            Err(CycleError::OutOfRange {
                index: 0,
                value: 12
            })
        );
        assert_eq!(
            centred_distance(12, 0, 12, tie),
            Err(CycleError::OutOfRange {
                index: 1,
                value: 12
            })
        );
        assert_eq!(
            centred_distance(u32::MAX, u32::MAX, 0, tie),
            Err(CycleError::OutOfRange {
                index: 0,
                value: u32::MAX
            })
        );
    }
    println!("DS01: {checks} signed distance cases plus error priority passed");
}

#[derive(Debug, PartialEq)]
struct Label(u8);

fn finite_index() {
    let mut calls = 0;
    let index = OrbitIndex::new(
        [
            (Label(0), 0),
            (Label(1), 1),
            (Label(0), 6),
            (Label(2), 2),
            (Label(3), 9),
            (Label(4), 0),
        ],
        |r| {
            calls += 1;
            match r {
                0 => vec![0, 2, 2, 4],
                1 => vec![1, 3],
                6 => vec![6],
                2 => vec![2, 8],
                _ => vec![],
            }
        },
    );
    assert_eq!(calls, 6);
    assert_eq!(index.class_count(), 3);
    assert_eq!(index.lookup(&2), Some(&Label(0)));
    assert_eq!(index.lookup(&8), Some(&Label(2)));
    assert_eq!(index.lookup(&99), None);
    assert_eq!(
        index.members(&Label(0)).unwrap(),
        &BTreeSet::from([0, 2, 4, 6])
    );
    assert_eq!(index.members(&Label(2)).unwrap(), &BTreeSet::from([8]));
    assert!(index.members(&Label(3)).is_none());
    assert!(index.members(&Label(4)).is_none());
    assert_eq!(index.invariant(&Label(0), |x| x % 2), Some(0));
    assert_eq!(index.invariant(&Label(0), |x| *x), None);
    let mut invariant_calls = 0;
    assert_eq!(
        index.invariant(&Label(99), |x| {
            invariant_calls += 1;
            *x
        }),
        None
    );
    assert_eq!(invariant_calls, 0);
    let groups = index.classify([8, 2, 1, 2, 99, 0, 3, 8]);
    assert_eq!(
        groups,
        vec![
            (&Label(0), vec![2, 2, 0]),
            (&Label(1), vec![1, 3]),
            (&Label(2), vec![8, 8])
        ]
    );
    assert!(index.classify(Vec::<i32>::new()).is_empty());
    assert_eq!(calls, 6);
    let empty = OrbitIndex::new(Vec::<(Label, i32)>::new(), |_| [0]);
    assert_eq!(empty.class_count(), 0);
    assert!(empty.lookup(&0).is_none());
    assert!(empty.members(&Label(0)).is_none());
    assert_eq!(empty.invariant(&Label(0), |x| *x), None);
    assert!(empty.classify([0, 0]).is_empty());
    println!("DS02: overlap, repeated labels/images/queries, stable grouping, missing/empty/nonconstant invariants passed");
}

#[derive(Debug, PartialEq)]
struct State(i32);
#[derive(Debug, PartialEq)]
struct Failure(&'static str);
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Failure {}

fn chains() {
    let mut calls = Vec::new();
    let err = try_chain(State(3), [2, 1, 0, 99], |s, divisor| {
        calls.push(divisor);
        if divisor == 0 {
            Err(Failure("zero divisor"))
        } else {
            Ok(State(s.0 / divisor))
        }
    })
    .unwrap_err();
    assert_eq!(err.index, 2);
    assert_eq!(err.error, Failure("zero divisor"));
    assert_eq!(err.to_string(), "step 2 failed: zero divisor");
    let source = std::error::Error::source(&err).unwrap();
    assert_eq!(
        source.downcast_ref::<Failure>(),
        Some(&Failure("zero divisor"))
    );
    assert_eq!(calls, [2, 1, 0]);
    let first = try_chain(State(3), [0, 99], |_, divisor| {
        Err::<State, _>(Failure(if divisor == 0 { "first" } else { "suffix" }))
    })
    .unwrap_err();
    assert_eq!(first.index, 0);
    assert_eq!(first.error, Failure("first"));
    let empty = try_chain(State(3), [], |_, _: i32| -> Result<State, Failure> {
        panic!("empty evaluated")
    })
    .unwrap();
    assert_eq!(empty, [State(3)]);
    let trace = try_chain(State(1), [2, -1, 8], |s, delta| {
        Ok::<_, Failure>(State(s.0 + delta))
    })
    .unwrap();
    assert_eq!(trace, [State(1), State(3), State(2), State(10)]);
    println!(
        "DS03: non-Clone state/error, empty/success/first/late failure and untouched suffix passed"
    );
}

fn image(mut points: [u8; 4], n: u8, reflect: bool) -> [u8; 4] {
    for p in &mut points {
        *p = (if reflect {
            i16::from(n) - i16::from(*p)
        } else {
            i16::from(n) + i16::from(*p)
        })
        .rem_euclid(12) as u8;
    }
    points.sort_unstable();
    points
}

fn catalogue() {
    let mut named = BTreeMap::new();
    let expected_sizes = [12, 12, 12, 6, 6, 12, 12, 24, 24, 24, 24, 24, 24, 12];
    let expected_degrees = [8, 4, 8, 4, 8, 4, 4, 5, 6, 4, 5, 4, 6, 6];
    for &orbit in Orbit::all() {
        let [a, b, c] = orbit.representative().intervals();
        let rep = [0, a % 12, (a + b) % 12, (a + b + c) % 12];
        for n in 0..12 {
            for reflect in [false, true] {
                named.entry(image(rep, n, reflect)).or_insert(orbit);
            }
        }
    }
    assert_eq!(named.len(), 228);
    let mut all = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    all.push(PcChord::new([a, b, c, d]).unwrap());
                }
            }
        }
    }
    assert_eq!(all.len(), 495);
    let mut action_checks = 0;
    for chord in &all {
        let expected = named.get(&chord.pcs()).copied();
        assert_eq!(q::classify_orbit(chord), expected);
        assert_eq!(chord.is_legal(), expected.is_some());
        if expected.is_some() {
            for n in 0..12 {
                for reflect in [false, true] {
                    let points = image(chord.pcs(), n, reflect);
                    let actual = if reflect {
                        q::invert_transpose(chord, n)
                    } else {
                        q::transpose(chord, n)
                    };
                    assert_eq!(actual.pcs(), points);
                    assert_eq!(q::classify_orbit(&actual), expected);
                    action_checks += 1;
                }
            }
        }
    }
    let space = BaseSpace::new();
    assert_eq!(space.len(), 228);
    let mut counts = BTreeMap::<Orbit, usize>::new();
    for (&points, &orbit) in &named {
        let chord = PcChord::new(points).unwrap();
        *counts.entry(orbit).or_default() += 1;
        assert_eq!(space.degree(&chord), Some(orbit.degree()));
        let degree = named
            .keys()
            .filter(|other| {
                let removed: Vec<_> = points
                    .iter()
                    .filter(|p| !other.contains(p))
                    .copied()
                    .collect();
                let added: Vec<_> = other
                    .iter()
                    .filter(|p| !points.contains(p))
                    .copied()
                    .collect();
                removed.len() == 1
                    && added.len() == 1
                    && matches!(
                        (i16::from(removed[0]) - i16::from(added[0])).rem_euclid(12),
                        1 | 11
                    )
            })
            .count();
        assert_eq!(space.degree(&chord), Some(degree));
    }
    for (i, &orbit) in Orbit::all().iter().enumerate() {
        assert_eq!(counts.get(&orbit), Some(&expected_sizes[i]));
        assert_eq!(orbit.size(), expected_sizes[i]);
        assert_eq!(orbit.degree(), expected_degrees[i]);
        let quartal = QuartalOrbit::from_quintal(&orbit);
        assert_eq!(quartal.to_quintal(), orbit);
        assert_eq!(quartal.size(), expected_sizes[i]);
        assert_eq!(quartal.degree(), expected_degrees[i]);
        let [a, b, c] = orbit.representative().intervals();
        assert_eq!(
            quartal.representative().intervals(),
            [12 - c, 12 - b, 12 - a]
        );
    }
    let requests: Vec<_> = all
        .iter()
        .rev()
        .chain(&all)
        .chain(&all[30..55])
        .copied()
        .collect();
    let mut grouped = BTreeMap::<Orbit, Vec<PcChord>>::new();
    for chord in &requests {
        if let Some(&orbit) = named.get(&chord.pcs()) {
            grouped.entry(orbit).or_default().push(*chord);
        }
    }
    assert_eq!(q::classify_all(&requests), grouped);
    let a = Orbit::Q777;
    let b = Orbit::Q787;
    assert_eq!(a.degree(), b.degree());
    assert_ne!(a, b);
    let representative = |orbit: Orbit| {
        let [a, b, c] = orbit.representative().intervals();
        PcChord::new([0, a % 12, (a + b) % 12, (a + b + c) % 12]).unwrap()
    };
    let indexed = OrbitIndex::new(
        Orbit::all().iter().map(|&o| (o, representative(o))),
        q::orbit,
    );
    assert_eq!(indexed.class_count(), 14);
    for &o in Orbit::all() {
        assert_eq!(indexed.members(&o).unwrap().len(), o.size());
        assert_eq!(
            indexed.invariant(&o, |chord| space.degree(chord).unwrap()),
            Some(o.degree())
        );
    }
    let mixed = OrbitIndex::new(
        [
            ("mixed", representative(Orbit::Q777)),
            ("mixed", representative(Orbit::Q767)),
        ],
        q::orbit,
    );
    assert_eq!(mixed.class_count(), 1);
    assert_eq!(
        mixed.invariant(&"mixed", |chord| space.degree(chord).unwrap()),
        None
    );
    assert!(mixed.members(&"missing").is_none());
    assert_eq!(
        mixed.invariant(&"missing", |chord| space.degree(chord).unwrap()),
        None
    );
    let equal_degrees = OrbitIndex::new([(a, representative(a)), (b, representative(b))], q::orbit);
    assert_eq!(equal_degrees.class_count(), 2);
    assert_eq!(
        equal_degrees.invariant(&a, |chord| space.degree(chord).unwrap()),
        Some(8)
    );
    assert_eq!(
        equal_degrees.invariant(&b, |chord| space.degree(chord).unwrap()),
        Some(8)
    );
    let set = PcChord::new([0, 7, 2, 9]).unwrap();
    assert_eq!(q::invert_transpose(&set, 9), set);
    assert_eq!(q::orbit(&set).len(), 12);
    let word = [0, 7, 2, 9];
    let reflected = word.map(|p| (9 + 12 - p) % 12);
    assert_eq!(reflected, [9, 2, 7, 0]);
    assert_ne!(word, reflected);
    let stack = PcStack::new(StackKind::Quintal, word).unwrap();
    assert_eq!(stack.to_pc_chord(), set);
    println!("MS02: 495 subsets, 228 legal, {action_checks} legal actions, graph degrees, 14 names, quartal metadata and repeated grouping passed");
}

fn musical_chains_and_spelling() {
    let mut nr_cases = 0;
    for letter in 0..7 {
        for accidental in -2..=2 {
            let pitch = Pitch::new(NoteLetter::from_index(letter), accidental);
            for quality in [Quality::Major, Quality::Minor] {
                let chord = Chord::new(pitch, quality, Number::Triad);
                let ops = [
                    NROperation::P,
                    NROperation::L,
                    NROperation::R,
                    NROperation::P,
                    NROperation::R,
                    NROperation::L,
                ];
                let mut expected = vec![chord.clone()];
                let mut pc = pitch.as_u8();
                let mut major = quality == Quality::Major;
                for op in ops {
                    let delta = match op {
                        NROperation::P => 0,
                        NROperation::L => {
                            if major {
                                4
                            } else {
                                8
                            }
                        }
                        NROperation::R => {
                            if major {
                                9
                            } else {
                                3
                            }
                        }
                    };
                    pc = (pc + delta) % 12;
                    major = !major;
                    expected.push(Chord::new(
                        Pitch::from_u8(pc),
                        if major {
                            Quality::Major
                        } else {
                            Quality::Minor
                        },
                        Number::Triad,
                    ));
                }
                let actual = nr::transform_chain(&chord, &ops).unwrap();
                assert_eq!(actual, expected);
                assert_eq!(
                    actual.iter().map(|c| c.root()).collect::<Vec<_>>(),
                    expected.iter().map(|c| c.root()).collect::<Vec<_>>()
                );
                nr_cases += 1;
            }
            let invalid = Chord::new(pitch, Quality::Diminished, Number::Triad);
            assert_eq!(
                nr::transform_chain(&invalid, &[]).unwrap(),
                [invalid.clone()]
            );
            assert_eq!(
                nr::transform_chain(&invalid, &[NROperation::P])
                    .unwrap_err()
                    .to_string(),
                "Neo-Riemannian operations only apply to major/minor triads"
            );
            let seventh = Chord::new(pitch, Quality::Major, Number::Seventh);
            assert_eq!(
                nr::transform_chain(&seventh, &[NROperation::L])
                    .unwrap_err()
                    .to_string(),
                "Neo-Riemannian operations only apply to major/minor triads"
            );
        }
    }
    let mut symbol_cases = 0;
    for letter in 0..7 {
        for accidental in -2..=2 {
            let root = Pitch::new(NoteLetter::from_index(letter), accidental);
            for step in [5, 7] {
                let pcs = std::array::from_fn(|i| (root.as_u8() + (i as u8) * step) % 12);
                let mut pitches = pcs.map(Pitch::from_u8);
                pitches[0] = root;
                let symbol = OthSymbol::from_pitch_order(pitches).unwrap();
                let opened = symbol.open_pitches();
                assert_eq!(opened[0], root);
                for i in 1..4 {
                    let delta = if step == 7 { 4 * i } else { 3 * i };
                    let letter = NoteLetter::from_index(letter + delta as u8);
                    let natural = Pitch::new(letter, 0).as_u8();
                    let signed =
                        expected_distance(12, u32::from(natural), u32::from(pcs[i]), false) as i8;
                    let expected = if signed.abs() <= 2 {
                        Pitch::new(letter, signed)
                    } else {
                        Pitch::from_u8(pcs[i])
                    };
                    assert_eq!(opened[i], expected);
                }
                symbol_cases += 1;
            }
        }
    }
    println!("MS01/MS03: {nr_cases} spelled NR chains, 70 invalid/empty domains, {symbol_cases} public symbol spelling cases passed");
}

fn main() {
    distances();
    finite_index();
    chains();
    catalogue();
    musical_chains_and_spelling();
    println!("independent paired oracle passed");
}
