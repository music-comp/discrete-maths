use music_comp_discrete_maths::{
    geometry::{self, GeometryError},
    traversal::{self, Direction},
};
use music_comp_mt::quintal::{self, PcChord, QuintalError, VoicedChord};

fn permutations<const N: usize>() -> Vec<[usize; N]> {
    fn visit<const N: usize>(depth: usize, row: &mut [usize; N], out: &mut Vec<[usize; N]>) {
        if depth == N {
            out.push(*row);
            return;
        }
        for value in 0..N {
            if !row[..depth].contains(&value) {
                row[depth] = value;
                visit(depth + 1, row, out);
            }
        }
    }
    let mut out = Vec::new();
    visit(0, &mut [0; N], &mut out);
    out
}
fn graphs<const N: usize>() -> usize {
    let permutations = permutations::<N>();
    for mask in 0u64..(1u64 << (N * N)) {
        let edge = |a: usize, b: usize| mask & (1 << (a * N + b)) != 0;
        let want = permutations
            .iter()
            .copied()
            .filter(|p| p.windows(2).all(|w| edge(w[0], w[1])))
            .collect::<Vec<_>>();
        assert_eq!(
            traversal::DirectedPaths::<N>::new(edge)
                .paths()
                .collect::<Vec<_>>(),
            want,
            "graph N={N} mask={mask}"
        );
        assert_eq!(
            traversal::DirectedPaths::<N>::new(edge).first(),
            want.first().copied()
        );
    }
    1 << (N * N)
}
fn step<const N: usize>(
    period: u32,
    points: [i64; N],
    up: bool,
    low: i64,
    high: i64,
) -> Result<[i64; N], (usize, i128)> {
    let p = i128::from(period);
    let residues = points.map(|x| i128::from(x).rem_euclid(p));
    let mut out = points;
    for i in 0..N {
        let distance = residues
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, &other)| {
                if up {
                    (other - residues[i]).rem_euclid(p)
                } else {
                    (residues[i] - other).rem_euclid(p)
                }
            })
            .min()
            .unwrap_or(p);
        let coordinate = i128::from(points[i]) + if up { distance } else { -distance };
        if coordinate < i128::from(low) || coordinate > i128::from(high) {
            return Err((i, coordinate));
        }
        out[i] = i64::try_from(coordinate).unwrap();
    }
    Ok(out)
}
fn geometry_checks() {
    for period in [1, 2, 3, 12, 97, u32::MAX] {
        for x in [
            i64::MIN,
            i64::MIN + 1,
            -100,
            -1,
            0,
            1,
            100,
            i64::MAX - 1,
            i64::MAX,
        ] {
            let points = [x, x.saturating_add(1), x.saturating_sub(2)];
            assert_eq!(
                geometry::project(period, points).unwrap(),
                points.map(|v| i128::from(v).rem_euclid(i128::from(period)) as u32)
            );
            for anchor in 0..3 {
                let shift = i128::from(points[anchor]).rem_euclid(i128::from(period))
                    - i128::from(points[anchor]);
                let expected = points.map(|v| i128::from(v) + shift);
                match expected
                    .iter()
                    .position(|&v| v < i128::from(i64::MIN) || v > i128::from(i64::MAX))
                {
                    Some(index) => assert_eq!(
                        geometry::representative(period, points, anchor),
                        Err(GeometryError::OutOfBounds {
                            index,
                            coordinate: expected[index]
                        })
                    ),
                    None => assert_eq!(
                        geometry::representative(period, points, anchor).unwrap(),
                        expected.map(|v| v as i64)
                    ),
                }
            }
        }
    }
    assert_eq!(
        geometry::project(12, [-1, 12, -1, 25]).unwrap(),
        [11, 0, 11, 1]
    );
    assert_eq!(
        geometry::align(
            [i64::MIN, i64::MIN + 1],
            0,
            i64::MAX - 1,
            i64::MIN..=i64::MAX
        )
        .unwrap(),
        [i64::MAX - 1, i64::MAX]
    );
    assert_eq!(
        geometry::align([3, -8, 30], 1, 0, -1..=20),
        Err(GeometryError::OutOfBounds {
            index: 2,
            coordinate: 38
        })
    );
    for period in 4..=13 {
        for a in 0..period {
            for b in a + 1..period {
                for c in b + 1..period {
                    let points = [
                        i64::from(c) - 2 * i64::from(period),
                        i64::from(a),
                        i64::from(b) + i64::from(period),
                    ];
                    for up in [false, true] {
                        let direction = if up {
                            Direction::Forward
                        } else {
                            Direction::Backward
                        };
                        for (low, high) in [(-100, 100), (-9, 20), (-100, 5)] {
                            if points.iter().any(|&v| v < low || v > high) {
                                continue;
                            }
                            let mut current = points;
                            let mut first_failure = None;
                            for count in 0..=6 {
                                let got = geometry::lift_steps(
                                    period,
                                    points,
                                    direction,
                                    low..=high,
                                    count,
                                );
                                if let Some((step_number, index, coordinate)) = first_failure {
                                    let err = got.unwrap_err();
                                    assert_eq!(err.step, step_number);
                                    assert_eq!(
                                        err.error,
                                        GeometryError::OutOfBounds { index, coordinate }
                                    );
                                } else {
                                    assert_eq!(*got.unwrap().last().unwrap(), current);
                                }
                                if first_failure.is_none() {
                                    match step(period, current, up, low, high) {
                                        Ok(next) => current = next,
                                        Err((index, coordinate)) => {
                                            first_failure = Some((count + 1, index, coordinate))
                                        }
                                    }
                                }
                            }
                        }
                        let once = geometry::lift(period, points, direction, -100..=100).unwrap();
                        let back = geometry::lift(
                            period,
                            once,
                            if up {
                                Direction::Backward
                            } else {
                                Direction::Forward
                            },
                            -100..=100,
                        )
                        .unwrap();
                        assert_eq!(back, points);
                        assert_eq!(
                            *geometry::lift_steps(period, points, direction, -100..=100, 3)
                                .unwrap()
                                .last()
                                .unwrap(),
                            points.map(|v| v + if up {
                                i64::from(period)
                            } else {
                                -i64::from(period)
                            })
                        );
                    }
                }
            }
        }
    }
    for direction in [Direction::Forward, Direction::Backward] {
        assert!(geometry::lift(12, [0, 12], direction, 20..=10).is_err());
        assert!(geometry::lift_steps(12, [0, 12], direction, 0..=127, 0).is_err());
    }
    assert_eq!(
        geometry::lift(12, [i64::MAX], Direction::Forward, i64::MIN..=i64::MAX),
        Err(GeometryError::OutOfBounds {
            index: 0,
            coordinate: i128::from(i64::MAX) + 12
        })
    );
    assert_eq!(
        geometry::lift(12, [i64::MIN], Direction::Backward, i64::MIN..=i64::MAX),
        Err(GeometryError::OutOfBounds {
            index: 0,
            coordinate: i128::from(i64::MIN) - 12
        })
    );
    println!("signed projection representative alignment and repeated lift checks passed");
}
fn musical_step(points: [u8; 4], up: bool) -> Result<[u8; 4], QuintalError> {
    let residues = points.map(|p| p % 12);
    for i in 0..4 {
        for j in i + 1..4 {
            if residues[i] == residues[j] {
                return Err(QuintalError::DuplicatePitchClasses);
            }
        }
    }
    match step(12, points.map(i64::from), up, 0, 127) {
        Ok(next) => {
            let mut out = next.map(|v| v as u8);
            out.sort();
            Ok(out)
        }
        Err((voice, pitch)) => Err(QuintalError::MidiPitchOutOfRange {
            voice,
            pitch: pitch as i16,
        }),
    }
}
fn musical_checks() {
    let permutations = permutations::<4>();
    let mut legal = 0;
    let mut differences = 0;
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                for d in c + 1..12 {
                    let pcs = [a, b, c, d];
                    let chord = PcChord::new(pcs).unwrap();
                    let selected = |low, high| {
                        permutations.iter().map(|p| p.map(|i| pcs[i])).find(|p| {
                            p.windows(2)
                                .all(|w| (low..=high).contains(&((w[1] + 12 - w[0]) % 12)))
                        })
                    };
                    let quintal = selected(6, 8);
                    let quartal = selected(4, 6);
                    assert_eq!(
                        chord
                            .quintal_stack()
                            .map(|s| s.pitch_classes_in_stack_order()),
                        quintal
                    );
                    assert_eq!(
                        chord
                            .quartal_stack()
                            .map(|s| s.pitch_classes_in_stack_order()),
                        quartal
                    );
                    if let Some(mut q) = quintal {
                        legal += 1;
                        q.reverse();
                        if Some(q) != quartal {
                            differences += 1;
                        }
                    }
                    for octave in [-1, 0, 3, 7, 8] {
                        if let Some(q) = quintal {
                            let mut pitches = [0i16; 4];
                            pitches[0] = 12 * (octave + 1) + i16::from(q[0]);
                            for i in 1..4 {
                                pitches[i] =
                                    pitches[i - 1] + i16::from((q[i] + 12 - q[i - 1]) % 12);
                            }
                            let expected = match pitches.iter().position(|p| !(0..=127).contains(p))
                            {
                                Some(voice) => Err(QuintalError::MidiPitchOutOfRange {
                                    voice,
                                    pitch: pitches[voice],
                                }),
                                None => Ok(pitches.map(|p| p as u8)),
                            };
                            assert_eq!(
                                quintal::quintal_root(&chord, octave as i8).map(|v| v.pitches()),
                                expected
                            );
                        }
                    }
                }
            }
        }
    }
    assert_eq!(legal, 228);
    assert_eq!(differences, 13);
    let mut inputs = 0;
    for a in (0..125u8).step_by(3) {
        for b in (a + 1..126).step_by(7) {
            for c in (b + 1..127).step_by(5) {
                for d in (c + 1..128).step_by(3) {
                    let points = [a, b, c, d];
                    let voiced = VoicedChord::new(points).unwrap();
                    assert_eq!(
                        voiced.pitch_classes_in_voice_order(),
                        points.map(|p| p % 12)
                    );
                    for up in [false, true] {
                        let got = if up {
                            quintal::t1(&voiced)
                        } else {
                            quintal::t_minus1(&voiced)
                        };
                        assert_eq!(got.map(|v| v.pitches()), musical_step(points, up));
                    }
                    let mut expected = Ok([points; 4]);
                    let mut now = points;
                    for count in 1..4 {
                        match musical_step(now, true) {
                            Ok(next) => {
                                now = next;
                                if let Ok(ref mut cycle) = expected {
                                    cycle[count] = next;
                                }
                            }
                            Err(e) => {
                                expected = Err(e);
                                break;
                            }
                        }
                    }
                    assert_eq!(
                        quintal::inversion_cycle(&voiced).map(|cycle| cycle.map(|v| v.pitches())),
                        expected
                    );
                    inputs += 1;
                }
            }
        }
    }
    let chord = VoicedChord::new([48, 55, 62, 69]).unwrap();
    assert_eq!(quintal::t1(&chord).unwrap().pitches(), [50, 57, 67, 72]);
    assert_eq!(
        quintal::inversion_cycle(&VoicedChord::new([103, 108, 113, 118]).unwrap()).unwrap()[3]
            .pitches(),
        [113, 118, 120, 127]
    );
    println!("musical selection checked all 495 sets 228 legal 13 independent quartal choices and {inputs} sampled MIDI tuples");
}
fn main() {
    let graphs = graphs::<0>() + graphs::<1>() + graphs::<2>() + graphs::<3>() + graphs::<4>();
    println!("directed lexical paths checked {graphs} graphs including all self-loop choices through order four");
    geometry_checks();
    musical_checks();
}
