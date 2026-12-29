use std::collections::BTreeMap;

use music_comp_discrete_maths::{
    finite::CyclicSet,
    group::{FiniteAction, Permutation, PermutationGroup},
    traversal::PeriodicScale,
};

pub type Voices = [i16; 4];
pub type Classes = [u8; 4];

pub struct Catalogue {
    pub classes: Vec<Classes>,
    pub index: BTreeMap<Classes, usize>,
    // Eight global IDs per row, four successors in each family.
    pub voices: Vec<Voices>,
}

/// One entry per voice, including any octave doublings. Catalogue rows
/// separately require four distinct pitch classes.
fn sorted_pitch_classes(voices: Voices) -> Classes {
    let mut result = voices.map(|p| p.rem_euclid(12) as u8);
    result.sort_unstable();
    result
}

/// Each voice must move by the same integer number of octaves.
pub fn matches_by_common_octave_shift(a: Voices, b: Voices) -> bool {
    let delta = a[0] - b[0];
    delta % 12 == 0 && a.iter().zip(b).all(|(&x, y)| x - y == delta)
}

impl Catalogue {
    pub fn parse() -> Result<Self, Box<dyn std::error::Error>> {
        let mut sets = Vec::new();
        let mut index = BTreeMap::new();
        let mut voices = Vec::new();
        for line in include_str!("catalogue.txt").lines() {
            let row: Vec<u8> = line
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<_, _>>()?;
            assert_eq!(row.len(), 12);
            let set: Classes = row[..4].try_into()?;
            assert!(set.iter().all(|&p| p < 12));
            assert!(set.windows(2).all(|w| w[0] < w[1]));
            assert!(index.insert(set, sets.len()).is_none());
            sets.push(set);
            let scale = CyclicSet::new(12, set.map(u32::from))?;
            for seed in [&row[4..8], &row[8..12]] {
                let mut current: Voices = seed
                    .iter()
                    .map(|&p| i16::from(p))
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("four seed voices");
                assert_eq!(sorted_pitch_classes(current), set);
                assert!(current.windows(2).all(|w| w[0] < w[1]));
                assert!(current.iter().all(|&p| (0..=127).contains(&p)));
                let scale = PeriodicScale::new(&scale, i64::from(current[0]))?;
                let first = current;
                for _ in 0..4 {
                    voices.push(current);
                    current =
                        current.map(|p| scale.shift(i64::from(p), 1).unwrap().coordinate as i16);
                }
                assert_eq!(current, first.map(|p| p + 12));
            }
        }
        assert_eq!(sets.len(), 228);
        assert_eq!(voices.len(), 228 * 8);
        Ok(Self {
            classes: sets,
            index,
            voices,
        })
    }

    pub fn opening(&self) -> Result<usize, Box<dyn std::error::Error>> {
        let translation = Permutation::new((0..12).map(|x| (x + 1) % 12).collect())?;
        let inversion = Permutation::new((0..12).map(|x| (12 - x) % 12).collect())?;
        let group = PermutationGroup::new(12, &[translation, inversion], 24)?;
        assert_eq!(group.order(), 24);
        let action = FiniteAction::new(&group, self.classes.len(), |g| {
            let images = self
                .classes
                .iter()
                .map(|set| {
                    let mut image = set.map(|p| g.images()[usize::from(p)] as u8);
                    image.sort_unstable();
                    self.index[&image]
                })
                .collect();
            Permutation::new(images).expect("pitch maps permute the catalogue")
        })?;
        let opening_row = self.index[&[0, 2, 7, 9]];
        let orbit = action.orbit(opening_row)?;
        let representative = *orbit.iter().min().expect("nonempty orbit");
        let witness = action
            .witness(representative, opening_row)?
            .expect("same orbit");
        let destination = action
            .induced(witness)
            .unwrap()
            .apply(representative)
            .unwrap();
        assert_eq!(self.classes[destination], [0, 2, 7, 9]);
        let stabilizer = action.stabilizer(destination)?.len();
        assert_eq!(orbit.len() * stabilizer, group.order());
        println!(
            "T/I group {}, orbit {}, stabilizer {}, representative {:?}, witness {:?}",
            group.order(),
            orbit.len(),
            stabilizer,
            self.classes[representative],
            witness.images()
        );
        Ok(destination)
    }

    pub fn torsor(&self, row: usize) -> Result<(usize, usize), Box<dyn std::error::Error>> {
        let projection = music_comp_discrete_maths::fibre::Projection::new(
            self.classes.len() * 2,
            (0..self.classes.len() * 8).map(|id| id / 4).collect(),
        )?;
        let section = projection.section(
            &(0..self.classes.len() * 2)
                .map(|i| i * 4)
                .collect::<Vec<_>>(),
        )?;
        let cycle = Permutation::new(vec![1, 2, 3, 0])?;
        let group = PermutationGroup::new(4, std::slice::from_ref(&cycle), 4)?;
        let action = FiniteAction::new(&group, 4, Clone::clone)?;
        let torsor = music_comp_discrete_maths::fibre::Torsor::new(&projection, 2 * row, &action)?;
        let origin = section.states()[2 * row];
        let next = torsor.apply(origin, &cycle)?;
        let motion = torsor.relative(origin, next)?;
        assert_eq!(torsor.apply(origin, motion)?, next);
        assert_eq!(self.voices[row * 8], [48, 55, 62, 69]);
        assert_eq!(self.voices[row * 8 + 1], [50, 57, 67, 72]);
        println!(
            "Quintal section {:?}, successor {:?}",
            self.voices[row * 8],
            self.voices[row * 8 + 1]
        );
        Ok((origin, next))
    }

    pub fn row(&self, voices: Voices) -> usize {
        self.index[&sorted_pitch_classes(voices)]
    }

    pub fn carry(&self, voices: Voices, target: usize) -> Option<Voices> {
        let source = sorted_pitch_classes(voices);
        let destination = self.classes[target];
        let removed: Vec<_> = source
            .iter()
            .copied()
            .filter(|p| !destination.contains(p))
            .collect();
        let added: Vec<_> = destination
            .iter()
            .copied()
            .filter(|p| !source.contains(p))
            .collect();
        if removed.len() != 1 || added.len() != 1 {
            return None;
        }
        let delta = if (removed[0] + 1) % 12 == added[0] {
            1
        } else if (added[0] + 1) % 12 == removed[0] {
            -1
        } else {
            return None;
        };
        let slot = voices
            .iter()
            .position(|p| p.rem_euclid(12) as u8 == removed[0])?;
        let mut result = voices;
        result[slot] = result[slot].checked_add(delta)?;
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_common_octave_shift_preserves_the_voicing() {
        let opening = [48, 55, 62, 69];
        let raised_top = [48, 55, 62, 81];
        assert_eq!(
            sorted_pitch_classes(opening),
            sorted_pitch_classes(raised_top)
        );
        assert!(matches_by_common_octave_shift(
            opening,
            opening.map(|p| p + 24)
        ));
        assert!(!matches_by_common_octave_shift(opening, raised_top));
        assert!(!matches_by_common_octave_shift(
            opening,
            opening.map(|p| p + 1)
        ));
    }
}
