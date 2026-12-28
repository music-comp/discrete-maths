//! Independent public-client oracle: no arguments, production examples, or private APIs.
//! Copy to src/bin/oracle.rs in a client depending only on music-comp-discrete-maths.

use music_comp_discrete_maths::group::{FiniteAction, GroupError, Permutation, PermutationGroup};

fn product<const N: usize>(left: &[usize; N], right: &[usize; N]) -> [usize; N] {
    std::array::from_fn(|i| left[right[i]])
}

fn identity<const N: usize>() -> [usize; N] {
    std::array::from_fn(|i| i)
}

fn closure<const N: usize>(generators: &[[usize; N]]) -> Vec<[usize; N]> {
    let mut elements = vec![identity()];
    let mut head = 0;
    while head < elements.len() {
        for generator in generators {
            let candidate = product(&elements[head], generator);
            if !elements.contains(&candidate) {
                elements.push(candidate);
            }
        }
        head += 1;
    }
    elements
}

fn all_permutations<const N: usize>() -> Vec<[usize; N]> {
    fn visit<const N: usize>(at: usize, values: &mut [usize; N], out: &mut Vec<[usize; N]>) {
        if at == N {
            out.push(*values);
            return;
        }
        for i in at..N {
            values.swap(at, i);
            visit(at + 1, values, out);
            values.swap(at, i);
        }
    }
    let mut out = Vec::new();
    visit(0, &mut identity(), &mut out);
    out.sort();
    out
}

fn sorted<const N: usize>(mut elements: Vec<[usize; N]>) -> Vec<[usize; N]> {
    elements.sort();
    elements
}

fn error(action: &FiniteAction, from: usize, to: usize, point: usize) {
    let expected = GroupError::PointOutOfRange {
        point,
        points: action.points(),
    };
    match action.transporters(from, to) {
        Err(actual) => assert_eq!(actual, expected, "transporter validation order"),
        Ok(_) => panic!("invalid points accepted before iterator consumption"),
    }
    assert_eq!(action.witness(from, to).unwrap_err(), expected);
}

fn check<const N: usize, const P: usize>(
    label: &str,
    generators: &[[usize; N]],
    image: impl Fn(&[usize; N]) -> [usize; P],
    full_symmetric: bool,
) -> (FiniteAction, usize) {
    let expected_group = closure(generators);
    if full_symmetric {
        assert_eq!(sorted(expected_group.clone()), all_permutations());
    }
    let generators: Vec<_> = generators
        .iter()
        .map(|g| Permutation::new(g.to_vec()).unwrap())
        .collect();
    let group = PermutationGroup::new(N, &generators, expected_group.len()).unwrap();
    let actual_group: Vec<[usize; N]> = group
        .elements()
        .iter()
        .map(|g| g.images().try_into().unwrap())
        .collect();
    assert_eq!(
        actual_group, expected_group,
        "{label}: independent BFS order"
    );
    let action = FiniteAction::new(&group, P, |g| {
        let raw = g.images().try_into().unwrap();
        Permutation::new(image(&raw).to_vec()).unwrap()
    })
    .unwrap();
    let induced: Vec<_> = expected_group.iter().map(&image).collect();
    let mut distinct_induced = induced.clone();
    distinct_induced.sort();
    distinct_induced.dedup();
    assert_eq!(action.image_size(), distinct_induced.len());
    let expected_kernel: Vec<_> = expected_group
        .iter()
        .zip(&induced)
        .filter(|(_, map)| **map == identity::<P>())
        .map(|(g, _)| *g)
        .collect();
    let actual_kernel: Vec<[usize; N]> = action
        .kernel()
        .iter()
        .map(|g| g.images().try_into().unwrap())
        .collect();
    assert_eq!(actual_kernel, expected_kernel);

    let mut queries = 0;
    let mut witnesses = 0;
    let mut wrong_sides = 0;
    for from in 0..P {
        for to in 0..P {
            let expected: Vec<_> = expected_group
                .iter()
                .filter(|g| image(g)[from] == to)
                .copied()
                .collect();
            let actual: Vec<_> = action.transporters(from, to).unwrap().collect();
            let actual_raw: Vec<[usize; N]> = actual
                .iter()
                .map(|g| g.images().try_into().unwrap())
                .collect();
            assert_eq!(
                actual_raw, expected,
                "{label}: exact ordered list {from}->{to}"
            );
            for (reference, raw) in actual.iter().zip(&expected) {
                let index = expected_group.iter().position(|g| g == raw).unwrap();
                assert!(
                    std::ptr::eq(*reference, &action.group().elements()[index]),
                    "borrow must reference owned group element"
                );
            }
            let first = action.witness(from, to).unwrap();
            match (first, actual.first()) {
                (Some(w), Some(t)) => assert!(std::ptr::eq(w, *t)),
                (None, None) => {}
                _ => panic!("single witness differs from first complete result"),
            }
            if from == to {
                let stabilizer: Vec<[usize; N]> = action
                    .stabilizer(from)
                    .unwrap()
                    .iter()
                    .map(|g| g.images().try_into().unwrap())
                    .collect();
                assert_eq!(actual_raw, stabilizer, "{label}: ordered diagonal");
            }
            let expected_set = sorted(expected.clone());
            let source_stabilizer: Vec<_> = expected_group
                .iter()
                .filter(|g| image(g)[from] == from)
                .collect();
            let target_stabilizer: Vec<_> = expected_group
                .iter()
                .filter(|g| image(g)[to] == to)
                .collect();
            for w in &expected {
                let source_right =
                    sorted(source_stabilizer.iter().map(|h| product(w, h)).collect());
                let target_left = sorted(target_stabilizer.iter().map(|h| product(h, w)).collect());
                assert_eq!(source_right, expected_set, "{label}: w Stab(source)");
                assert_eq!(target_left, expected_set, "{label}: Stab(target) w");
                let source_wrong =
                    sorted(source_stabilizer.iter().map(|h| product(h, w)).collect());
                if source_wrong != expected_set {
                    wrong_sides += 1;
                }
            }
            queries += 1;
            witnesses += actual.len();
        }
    }
    error(&action, P, P + 1, P);
    error(&action, usize::MAX, 0, usize::MAX);
    if P > 0 {
        error(&action, 0, P, P);
        error(&action, 0, usize::MAX, usize::MAX);
    } else {
        error(&action, 0, usize::MAX, 0);
    }
    println!(
        "{label}: group={}, image={}, kernel={}, ordered_queries={queries}, witnesses={witnesses}, wrong_side_counterexamples={wrong_sides}; eager_errors=pass; pointer_and_first_witness=pass",
        action.group().order(),
        action.image_size(),
        action.kernel().len()
    );
    (action, wrong_sides)
}

// A pairing is encoded by each slot's partner. Relabelling is direct conjugation
// of this partner lookup; no canonical-pair routine or production induced map.
const PAIRINGS: [[usize; 4]; 3] = [[1, 0, 3, 2], [2, 3, 0, 1], [3, 2, 1, 0]];

fn pairing_image(g: &[usize; 4]) -> [usize; 3] {
    std::array::from_fn(|pairing| {
        let mut relabelled = [0; 4];
        for slot in 0..4 {
            relabelled[g[slot]] = g[PAIRINGS[pairing][slot]];
        }
        PAIRINGS.iter().position(|p| *p == relabelled).unwrap()
    })
}

fn main() {
    let s4_generators = [[1, 0, 2, 3], [1, 2, 3, 0]];
    let (s4, wrong) = check("S4 labelled pairings", &s4_generators, pairing_image, true);
    assert_eq!(
        (s4.group().order(), s4.image_size(), s4.kernel().len()),
        (24, 6, 4)
    );
    for from in 0..3 {
        for to in 0..3 {
            assert_eq!(s4.transporters(from, to).unwrap().count(), 8);
        }
    }
    assert!(
        wrong > 0,
        "pairing stabilizer must expose a wrong coset side"
    );
    let (s4_reordered, _) = check(
        "S4 reversed generator order",
        &[s4_generators[1], s4_generators[0]],
        pairing_image,
        true,
    );
    assert_ne!(s4.group().elements(), s4_reordered.group().elements());

    let (s3, wrong) = check(
        "S3 natural non-normal stabilizer",
        &[[1, 0, 2], [1, 2, 0]],
        |g| *g,
        true,
    );
    assert_eq!(s3.stabilizer(0).unwrap().len(), 2);
    assert!(
        wrong > 0,
        "faithful S3 action must expose reversed coset product"
    );

    let (disconnected, _) = check(
        "C2 disconnected with two fixed points",
        &[[1, 0]],
        |g| [g[0], g[1], 2, 3],
        true,
    );
    assert_eq!(disconnected.transporters(0, 2).unwrap().count(), 0);
    assert_eq!(disconnected.witness(0, 2).unwrap(), None);
    assert_eq!(disconnected.transporters(2, 2).unwrap().count(), 2);
    assert_eq!(disconnected.transporters(2, 3).unwrap().count(), 0);

    let (singleton, _) = check(
        "Identity-only singleton",
        &[] as &[[usize; 0]],
        |_| [0],
        true,
    );
    assert_eq!(singleton.transporters(0, 0).unwrap().count(), 1);
    let (zero, _) = check(
        "Nontrivial group on empty carrier",
        &[[1, 0]],
        |_| [] as [usize; 0],
        true,
    );
    assert_eq!(
        (
            zero.group().order(),
            zero.points(),
            zero.image_size(),
            zero.kernel().len()
        ),
        (2, 0, 1, 2)
    );
    println!(
        "PASS: independent exhaustive small-action oracle; no production examples or catalogue inputs"
    );
}
