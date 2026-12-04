use crate::util::bounded::Bounded;
use crate::util::coordinates::{Diff, Index2D};
use itertools::Itertools;
use num_traits::ToPrimitive;

#[allow(dead_code)]
pub fn get_num_squares(lines: &[String]) -> usize {
    get_squares(lines, |forest, pos|
        (1..forest.width)
            .map(|n| n.to_i32().unwrap())
            .map(|box_size|
                vec!(
                    (pos + Diff(0, box_size)).unwrap(),
                    (pos + Diff(box_size, 0)).unwrap(),
                    (pos + Diff(box_size, box_size)).unwrap(),
                )
            ).take_while(|corners| corners.iter().all(|pos| forest.is_within(pos)))
            .collect_vec()
    )
}

#[allow(dead_code)]
pub fn get_num_rotatable_squares(lines: &[String]) -> usize {
    get_squares(lines, |forest, pos|
        (1..forest.width)
            .map(|n| n.to_i32().unwrap())
            .flat_map(|box_size|
                (0..box_size).map(move |angle|
                    vec!(
                        pos + Diff(angle, box_size - angle),
                        pos + Diff(box_size - angle, -angle),
                        pos + Diff(box_size, box_size - (2 * angle)),
                    )
                )
            )
            .filter(|corners|
                corners.iter().all(|pos| pos.is_some_and(|pos| forest.is_within(&pos)))
            ).map(|corners|
                corners.iter().map(|pos| pos.unwrap()).collect_vec()
            ).collect_vec()
    )
}

fn get_squares(lines: &[String], get_candidates: fn(&Bounded<char>, Index2D) -> Vec<Vec<Index2D>>) -> usize {
    let forest = Bounded::from(lines);

    forest
        .get_all_coordinates_with_content_iter()
        .filter(|(_, &content)| content == '#')
        .flat_map(|(pos, _)| get_candidates(&forest, pos))
        .filter(|corners|
            corners.iter().all(|corner|
                forest.get(corner).is_some_and(|&value| value == '#')
            )
        ).count()
}
