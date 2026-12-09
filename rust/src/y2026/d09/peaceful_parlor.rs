use std::collections::{HashSet, VecDeque};
use itertools::Itertools;
use rustc_hash::FxHashSet;
use crate::util::bounded::Bounded;
use crate::util::coordinates::Index2D;
use crate::util::direction::Direction;
use crate::util::direction::Direction::{Down, Left, Right, Up};

#[allow(dead_code)]
pub fn get_trivial_cost(lines: &[String]) -> usize {
    get_map(lines).with_trivial_insertions()
        .get_all_coordinates_with_content_iter()
        .map(|(pos, &value)| count_cost(&pos, value))
        .sum()
}

#[allow(dead_code)]
pub fn get_complete_cost(lines: &[String]) -> usize {
    get_map(lines).with_inference_insertions()
        .get_all_coordinates_with_content_iter()
        .map(|(pos, value)| count_cost(&pos, *value))
        .sum()
}

impl Bounded<char> {
    fn with_trivial_insertions(&self) -> Bounded<char> {
        let mut current = self.clone();
        loop {
            let next = current
                .map_position(|&pos, value| current.discover_position(pos, *value, None));

            if next.content == current.content {
                return current;
            }

            current = next;
        }
    }

    fn with_inference_insertions(&self) -> Bounded<char> {
        let mut current = self.clone();
        loop {
            let trivial = current.with_trivial_insertions();
            let visited = &mut FxHashSet::default();

            let groups = trivial.get_all_coordinates_with_content_iter()
                .filter_map(|(coord, &value)| {
                    if value == '.' || value == '#' || visited.contains(&coord) {
                        return None
                    }

                    Some(trivial.get_ends(coord, visited))
                }).collect_vec();

            let next = trivial.map_position(|pos, &value| {
                if value != '.' {
                    return value;
                }

                if let Some(group) = groups.iter().filter(|group| group[0] == *pos).nth(0) {
                    return trivial.discover_position(*pos, value, Some((group[1], '#')))
                }

                if let Some(group) = groups.iter().filter(|group| group[1] == *pos).nth(0) {
                    return trivial.discover_position(*pos, value, Some((group[0], '#')))
                }

                '.'
            });

            if next.content == current.content {
                return current;
            }

            current = next;
        }
    }

    fn get_dirs(self: &Bounded<char>, pos: Index2D) -> Vec<Direction> {
        match self[&pos] {
            '|' => vec![Up, Down],
            '-' => vec![Left, Right],
            'J' => vec![Left, Up],
            'L' => vec![Up, Right],
            '7' => vec![Left, Down],
            'F' => vec![Right, Down],
            _ => vec![]
        }
    }

    fn get_ends(self: &Bounded<char>, pos: Index2D, visited: &mut FxHashSet<Index2D>) -> Vec<Index2D> {
        let mut ends = vec![];
        let mut to_visit = VecDeque::from_iter([pos]);

        while !to_visit.is_empty() {
            let pos = to_visit.pop_front().unwrap();

            if !visited.insert(pos) {
                continue
            }

            if self[&pos] == '.' {
                ends.push(pos)
            } else {
                self.get_dirs(pos).iter()
                    .filter_map(|dir| pos + dir)
                    .for_each(|i| to_visit.push_back(i))
            }
        }

        ends
    }

    fn discover_position(&self, pos: Index2D, value: char, overlay: Option<(Index2D, char)>) -> char {
        if value != '.' {
            return value;
        }

        let get_at = |dir: &Direction| (pos + dir)
            .and_then(|pos|
                overlay
                    .filter(|(position, _)| position == &pos)
                    .map(|(_, value)| value)
                    .or_else(|| self.get(&pos).copied())
            );

        let up = get_at(&Up);
        let down = get_at(&Down);
        let left = get_at(&Left);
        let right = get_at(&Right);

        let blocked_up = up.is_none_or(|c| ['L', 'J', '-', '#'].contains(&c));
        let blocked_down = down.is_none_or(|c| ['7', 'F', '-', '#'].contains(&c));
        let blocked_left = left.is_none_or(|c| ['7', 'J', '|', '#'].contains(&c));
        let blocked_right = right.is_none_or(|c| ['F', 'L', '|', '#'].contains(&c));

        match (blocked_up, blocked_down, blocked_left, blocked_right) {
            (true, true, _, _) => '-',
            (true, _, true, _) => 'F',
            (true, _, _, true) => '7',
            (_, true, true, _) => 'L',
            (_, true, _, true) => 'J',
            (_, _, true, true) => '|',
            _ => {
                let must_up = up.is_some_and(|c| ['7', 'F', '|'].contains(&c));
                let must_down = down.is_some_and(|c| ['L', 'J', '|'].contains(&c));
                let must_left = left.is_some_and(|c| ['F', 'L', '-'].contains(&c));
                let must_right = right.is_some_and(|c| ['7', 'J', '-'].contains(&c));

                match (must_up, must_down, must_left, must_right) {
                    (true, true, _, _) => '|',
                    (true, _, true, _) => 'J',
                    (true, _, _, true) => 'L',
                    (_, true, true, _) => '7',
                    (_, true, _, true) => 'F',
                    (_, _, true, true) => '-',
                    _ => '.'
                }
            }
        }
    }
}

fn count_cost(pos: &Index2D, value: char) -> usize {
    (1 + pos.1 + (pos.0 * 1000)) * match value {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0
    }
}

fn get_map(lines: &[String]) -> Bounded<char> {
    Bounded::from(lines)
}
