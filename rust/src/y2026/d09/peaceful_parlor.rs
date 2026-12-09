use crate::util::bounded::Bounded;
use crate::util::coordinates::Index2D;

#[allow(dead_code)]
pub fn get_most_common_ids_multiplied(lines: &[String]) -> usize {
    let map = get_map(lines);

    map.get_all_coordinates_with_content_iter()
        .map(|(pos, value)| count_cost(&pos, value))
        .sum()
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
