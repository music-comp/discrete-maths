//! External witness for the packaged provider. No mt-rs dependency.
use music_comp_discrete_maths::finite::{
    CyclicSet, combinations, distinct_rotation_indices, rooted_steps, single_exchange,
};
fn members(m: u32) -> Vec<u32> {
    (0..12).filter(|&i| m & (1 << i) != 0).collect()
}
fn image(points: &[u32], n: i64, sign: i128) -> Vec<u32> {
    let mut v = points
        .iter()
        .map(|&p| (i128::from(n) + sign * i128::from(p)).rem_euclid(12) as u32)
        .collect::<Vec<_>>();
    v.sort_unstable();
    v
}
fn main() {
    let mut classes = std::collections::BTreeSet::new();
    for mask in 0..4096 {
        let pts = members(mask);
        let set = CyclicSet::new(
            12,
            pts.iter().copied().rev().chain(pts.iter().map(|x| x + 12)),
        )
        .unwrap();
        assert_eq!(set.points(), pts);
        let mut images = std::collections::BTreeSet::new();
        for n in (0..12).chain([i64::MIN, i64::MAX]) {
            let pos = image(&pts, n, 1);
            let neg = image(&pts, n, -1);
            assert_eq!(set.translated(n).points(), pos);
            assert_eq!(set.reflected(n).points(), neg);
            images.extend([pos, neg]);
        }
        assert_eq!(
            set.orbit()
                .iter()
                .map(|s| s.points().to_vec())
                .collect::<Vec<_>>(),
            images.into_iter().collect::<Vec<_>>()
        );
        let counts = set.interval_class_counts();
        for k in 1..=6 {
            let shifted = ((mask << k) | (mask >> (12 - k))) & 4095;
            let intersections = u64::from((mask & shifted).count_ones());
            assert_eq!(
                counts.get(&k).copied().unwrap_or(0),
                if k == 6 {
                    intersections / 2
                } else {
                    intersections
                }
            );
        }
        let key = pts
            .iter()
            .map(|&root| {
                let v = image(&pts, -i64::from(root), 1);
                (*v.last().unwrap(), v, root)
            })
            .min();
        let expected = key.map_or_else(Vec::new, |(_, v, r)| {
            v.iter().map(|x| (x + r) % 12).collect()
        });
        assert_eq!(set.normal_order(), expected);
        classes.insert(set.prime_form().points().to_vec());
    }
    assert_eq!(classes.len(), 224);
    let mut expected = (0..4096u32)
        .filter(|m| m.count_ones() == 4)
        .map(members)
        .collect::<Vec<_>>();
    expected.sort();
    let groups = combinations::<4>(12).collect::<Vec<_>>();
    assert_eq!(groups.len(), 495);
    assert!(groups.iter().zip(&expected).all(|(x, y)| x.as_slice() == y));
    for a in &groups {
        for b in &groups {
            let left: Vec<_> = a.iter().filter(|x| !b.contains(x)).collect();
            let right: Vec<_> = b.iter().filter(|x| !a.contains(x)).collect();
            let diff = if left.len() == 1 {
                Some((*left[0], *right[0]))
            } else {
                None
            };
            assert_eq!(single_exchange(a, b), diff);
        }
    }
    let mut searches = 0;
    for period in 1..=7 {
        let all: Vec<_> = (0..(1 << period))
            .map(|m| CyclicSet::new(period, members(m)).unwrap())
            .collect();
        for (a, template) in all.iter().enumerate() {
            for (b, target) in all.iter().enumerate() {
                let expected = (0..period)
                    .filter(|r| (((a << r) | (a >> (period - r))) & b) == b)
                    .collect::<Vec<_>>();
                assert_eq!(
                    template.translated_containing(target).collect::<Vec<_>>(),
                    expected
                );
                assert_eq!(target.is_subset(template), a & b == b);
                searches += 1;
            }
        }
    }
    assert_eq!(searches, 21844);
    let rhythm = CyclicSet::new(16, [0, 4, 8, 12]).unwrap();
    let accents = CyclicSet::new(16, [1, 9]).unwrap();
    assert_eq!(
        rhythm.translated_containing(&accents).collect::<Vec<_>>(),
        [1, 5, 9, 13]
    );
    assert_eq!(rhythm.interval_class_counts()[&8], 2);
    assert_eq!(rooted_steps(16, 13, &[13, 1, 1, 5]).unwrap(), [0, 4, 0, 4]);
    assert_eq!(distinct_rotation_indices(&[3, 3, 2, 3, 3, 2]), [0, 1, 2]);
    let huge = CyclicSet::new(u32::MAX, [0, 1, u32::MAX - 1]).unwrap();
    assert_eq!(huge.prime_form().points(), [0, 1, 2]);
    assert_eq!(
        combinations::<2>(u32::MAX).take(2).collect::<Vec<_>>(),
        [[0, 1], [0, 2]]
    );
    println!(
        "PASS 4096 masks, 224 classes, 245025 exchanges, 21844 searches, rhythm and sparse extremes"
    );
}
