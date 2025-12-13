use crate::util::bounded::Bounded;
use crate::util::coordinates::{Diff, Index2D};
use itertools::Itertools;
use std::iter::successors;

static DIRECTIONS: &[Diff] = &[Diff(1, 1), Diff(1, 0), Diff(1, -1), Diff(0, 1), Diff(0, -1), Diff(-1, 1), Diff(-1, 0), Diff(-1, -1)];

static MAS: &[char] = &['M', 'A', 'S'];

#[allow(dead_code)]
pub fn find_all_xmas_simple(lines: &[String]) -> usize {
    Bounded::from(lines).find_all_xmas_simple()
}

impl Bounded<char> {
    fn find_all_xmas_simple(&self) -> usize {
        self.get_all_coordinates_iter().map(|position|
            match self[&position] {
                'X' => DIRECTIONS.iter().filter(|&dir| self.is_valid(&position, dir, MAS)).count(),
                _ => 0
            }
        ).sum()
    }

    fn is_valid(&self, start: &Index2D, diff: &Diff, word: &[char]) -> bool {
        let value = successors(start + diff, |prev| prev + diff)
            .map_while(|pos| self.get(&pos))
            .take(word.len())
            .copied()
            .collect_vec();
        
        value == *word
    }
}
