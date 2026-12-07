mod obscured_airfield;

#[cfg(test)]
mod tests {
    use crate::util::coordinates::Index2D;
    use crate::y2026::d06::obscured_airfield::{get_center, get_light_coordinates_at};
    use crate::{assert_aoc, run_for_file};
    use itertools::Itertools;
    use rstest::rstest;

    // #[rstest]
    // #[case::sample("sample", 6)]
    // #[case::input("input", 1594)]
    // fn part_1(#[case] file: &str, #[case] expected: usize) {
    //     let result = run_for_file(2026, 6, "Part 1", file, get_center);
    //     assert_aoc!(result, expected)
    // }

    #[rstest]
    #[case::sample("sample", "12;22", 7, [[11,20], [10,22], [12,20]])]
    #[case::input("input", "a", 2026, [[47,30], [29,59], [56,35]])]
    fn part_2(#[case] file: &str, #[case] expected: String, #[case] id: usize, #[case] light_positions: [[usize; 2]; 3]) {
        let result = run_for_file(2026, 6, "Part 2", file, |lines|
            get_light_coordinates_at(lines, id, light_positions.iter().map(Index2D::from_coords).collect_vec().as_slice()));

        assert_aoc!(result, expected)
    }
}
