mod word_pass;

#[cfg(test)]
mod tests {
    use crate::y2026::d08::word_pass::get_password;
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", "dceacbed")]
    #[case::input("input", "vvbgdvckbqrdkvcq")]
    fn part_1(#[case] file: &str, #[case] expected: String) {
        let result = run_for_file(2026, 8, "Part 1", file, get_password);
        assert_aoc!(result, expected)
    }

    // #[rstest]
    // #[case::sample("sample", "12,22", 7, [[11,20], [10,22], [12,20]])]
    // #[case::input("input", "31,47", 2026, [[47,30], [29,59], [56,35]])]
    // fn part_2(#[case] file: &str, #[case] expected: String, #[case] id: usize, #[case] light_positions: [[usize; 2]; 3]) {
    //     let result = run_for_file(2026, 8, "Part 2", file, |lines|
    //         get_light_coordinates_at(lines, id, light_positions.iter().map(Index2D::from_coords).collect_vec().as_slice()));
    //
    //     assert_aoc!(result, expected)
    // }
}
