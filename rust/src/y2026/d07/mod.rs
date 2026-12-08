mod lava_flows;

#[cfg(test)]
mod tests {
    use crate::y2026::d07::lava_flows::{get_position_of, get_position_of_complex};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", "10185,13797")]
    #[case::input("input", "11342,15364")]
    fn part_1(#[case] file: &str, #[case] expected: String) {
        let result = run_for_file(2026, 7, "Part 1", file, |lines|
            get_position_of(lines, "SHOVEL".to_string()));
        assert_aoc!(result, expected)
    }

    // #[rstest]
    // #[case::input("input", "a")]
    // fn part_2(#[case] file: &str, #[case] expected: String) {
    //     let result = run_for_file(2026, 7, "Part 2", file, |lines|
    //         get_position_of_complex(lines, "X".to_string()));
    //     assert_aoc!(result, expected)
    // }
}
