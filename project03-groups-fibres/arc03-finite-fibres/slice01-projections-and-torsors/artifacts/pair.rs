//! Match the bass in both directions. Does the flip commute with scalar successor?
use music_comp_discrete_maths::{
    fibre::{FibreError, Projection, Torsor},
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::PeriodicScale,
};
use music_comp_mt::{
    quartal::{quartal_inversion_cycle, quartal_root},
    quintal::*,
};
type Chord = [i64; 4];
fn lift(mut v: Chord, bass: i64) -> Chord {
    let d = bass - v[0];
    assert_eq!(d % 12, 0);
    v.iter_mut().for_each(|x| *x += d);
    v
}
fn main() {
    let mut matched = 0;
    let mut pairs = 0;
    for chord in enumerate_all() {
        let q = inversion_cycle(&quintal_root(&chord, 3).unwrap()).unwrap();
        let f = quartal_inversion_cycle(&quartal_root(&chord, 3).unwrap()).unwrap();
        let mut pool = Vec::new();
        pool.extend(q.map(|v| v.pitches().map(i64::from)));
        pool.extend(f.map(|v| v.pitches().map(i64::from)));
        let set = CyclicSet::new(12, chord.pcs().map(u32::from)).unwrap();
        let scale = PeriodicScale::new(&set, pool[0][0]).unwrap();
        let mut flip = Vec::new();
        let mut up = Vec::new();
        for (i, &v) in pool.iter().enumerate() {
            let target = v.map(|n| scale.shift(n, 1).unwrap().coordinate);
            let mut other = vec![];
            let mut successors = vec![];
            for (j, &w) in pool.iter().enumerate() {
                if i / 4 != j / 4 && (w[0] - v[0]) % 12 == 0 {
                    other.push(j);
                }
                if (w[0] - target[0]) % 12 == 0 && lift(w, target[0]) == target {
                    successors.push(j);
                }
            }
            assert_eq!((other.len(), successors.len()), (1, 1));
            flip.push(other[0]);
            up.push(successors[0]);
            let [a, b, c, d] = v;
            let aligned = lift(pool[other[0]], a);
            if i < 4 {
                assert_eq!(aligned, [a, b, d - 12, c]);
                matched += 1;
            } else {
                assert_eq!(aligned, [a, b, d, c + 12]);
            }
        }
        let u = Permutation::new(up).unwrap();
        let h = Permutation::new(flip).unwrap();
        assert_eq!(u.compose(&h), h.compose(&u));
        assert_eq!(h.compose(&h).unwrap(), Permutation::identity(8));
        let p = Projection::new(1, vec![0; 8]).unwrap();
        let scalar = PermutationGroup::new(8, std::slice::from_ref(&u), 4).unwrap();
        assert_eq!(scalar.order(), 4);
        let rotations = FiniteAction::new(&scalar, 8, Clone::clone).unwrap();
        assert!(matches!(
            Torsor::new(&p, 0, &rotations),
            Err(FibreError::NotTransitive { .. })
        ));
        let product = PermutationGroup::new(8, &[u, h], 8).unwrap();
        assert_eq!(product.order(), 8);
        let both = FiniteAction::new(&product, 8, Clone::clone).unwrap();
        let t = Torsor::new(&p, 0, &both).unwrap();
        for i in 0..8 {
            for j in 0..8 {
                assert_eq!(t.apply(i, t.relative(i, j).unwrap()).unwrap(), j);
                pairs += 1;
            }
        }
    }
    assert_eq!((matched, pairs), (912, 14592));
    println!("{matched} aligned dyad pairs and {pairs} ordered motions under C4 x C2");
}
