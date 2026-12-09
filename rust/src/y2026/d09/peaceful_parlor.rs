use crate::util::bounded::Bounded;
use crate::util::coordinates::Index2D;
use crate::util::direction::Direction::{Down, Left, Right, Up};

#[allow(dead_code)]
pub fn get_trivial_cost(lines: &[String]) -> usize {
    get_map(lines).with_trivial_insertions()
        .get_all_coordinates_with_content_iter()
        .map(|(pos, value)| count_cost(&pos, value))
        .sum()
}

#[allow(dead_code)]
pub fn get_complete_cost(lines: &[String]) -> usize {
    get_map(lines).with_trivial_insertions()
        .get_all_coordinates_with_content_iter()
        .map(|(pos, value)| count_cost(&pos, value))
        .sum()
}

impl Bounded<char> {
    fn with_trivial_insertions(&self) -> Bounded<char> {
        let mut current = self.clone();
        loop {
            let next = current
                .map_position(|pos, value| current.discover_position(pos, value));

            if next.content == current.content {
                return current;
            }

            current = next;
        }
    }

    fn discover_position(&self, pos: &Index2D, value: &char) -> char {
        if *value != '.' {
            return *value;
        }

        let up = (pos + Up).and_then(|pos| self.get(&pos));
        let down = (pos + Down).and_then(|pos| self.get(&pos));
        let left = (pos + Left).and_then(|pos| self.get(&pos));
        let right = (pos + Right).and_then(|pos| self.get(&pos));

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
                let must_up = up.is_some_and(|value| ['7', 'F', '|'].contains(value));
                let must_down = down.is_some_and(|value| ['L', 'J', '|'].contains(value));
                let must_left = left.is_some_and(|value| ['F', 'L', '-'].contains(value));
                let must_right = right.is_some_and(|value| ['7', 'J', '-'].contains(value));

                match (must_up, must_down, must_left, must_right) {
                    (true, true, false, false) => '|',
                    (true, false, true, false) => 'J',
                    (true, false, false, true) => 'L',
                    (false, true, true, false) => '7',
                    (false, true, false, true) => 'F',
                    (false, false, true, true) => '-',
                    _ => '.'
                }
            }
        }
    }
}

fn count_cost(pos: &Index2D, value: &char) -> usize {
    (1 + pos.1 + (pos.0 * 1000)) * match *value {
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
