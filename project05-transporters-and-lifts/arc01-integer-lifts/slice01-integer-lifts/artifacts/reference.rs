//! Independent finite input generation and wider-integer pointwise expectations.
//! This is review-only arithmetic, not an alternative provider implementation.

#[derive(Clone, Debug)]
pub struct Case {
    pub images: Vec<usize>,
    pub offsets: Vec<i64>,
}

pub fn permutations(degree: usize) -> Vec<Vec<usize>> {
    let mut rows = vec![Vec::new()];
    for value in 0..degree {
        let mut next = Vec::new();
        for row in rows {
            for position in 0..=row.len() {
                let mut inserted = row.clone();
                inserted.insert(position, value);
                next.push(inserted);
            }
        }
        rows = next;
    }
    rows
}

pub fn vectors(degree: usize, alphabet: &[i64]) -> Vec<Vec<i64>> {
    let mut rows = vec![Vec::new()];
    for _ in 0..degree {
        rows = rows
            .into_iter()
            .flat_map(|row| {
                alphabet.iter().map(move |&value| {
                    let mut appended = row.clone();
                    appended.push(value);
                    appended
                })
            })
            .collect();
    }
    rows
}

pub fn cases(degree: usize) -> Vec<Case> {
    let shifts = vectors(degree, &[-1, 0, 1]);
    permutations(degree)
        .into_iter()
        .flat_map(|images| {
            shifts.iter().map(move |offsets| Case {
                images: images.clone(),
                offsets: offsets.clone(),
            })
        })
        .collect()
}

/// Follow literal pointwise tables using wider arithmetic; separately require
/// each intermediate coordinate to fit the public signed-width contract.
pub fn playback(route: &[&Case], rank: usize, coordinate: i64) -> Option<(usize, i64)> {
    let mut rank = rank;
    let mut coordinate = i128::from(coordinate);
    for edge in route {
        coordinate += i128::from(*edge.offsets.get(rank)?);
        if coordinate < i128::from(i64::MIN) || coordinate > i128::from(i64::MAX) {
            return None;
        }
        rank = *edge.images.get(rank)?;
    }
    Some((rank, i64::try_from(coordinate).ok()?))
}

/// The reverse table is indexed by the *target* of each original rank.
pub fn inverse(case: &Case) -> Option<Case> {
    let mut images = vec![0; case.images.len()];
    let mut offsets = vec![0; case.images.len()];
    for (source, &target) in case.images.iter().enumerate() {
        images[target] = source;
        offsets[target] = i64::try_from(-i128::from(case.offsets[source])).ok()?;
    }
    Some(Case { images, offsets })
}
