mod foggy_forest;

#[cfg(test)]
mod tests {
    use crate::y2026::d03::foggy_forest::{get_num_rotatable_squares, get_num_squares};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 5)]
    #[case::sample2("sample-2", 30)]
    #[case::input("input", 292)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 3, "Part 1", file, get_num_squares);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample", 6)]
    #[case::sample3("sample-3", 6)]
    #[case::sample4("sample-4", 196)]
    #[case::sample5("sample-5", 1)]
    #[case::input("input", 1021)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 3, "Part 2", file, get_num_rotatable_squares);
        assert_aoc!(result, expected)
    }
}
