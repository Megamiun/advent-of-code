mod dusty_shed;

#[cfg(test)]
mod tests {
    use crate::y2026::d01::dusty_shed::{get_least_common_ids_multiplied, get_most_common_ids_multiplied};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 186276)]
    #[case::input("input", 485695285)]
    fn part_1(#[case] file: &str, #[case] expected: i32) {
        let result = run_for_file(2026, 1, "Part 1", file, get_most_common_ids_multiplied);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample", 193050)]
    #[case::input("input", 104035328)]
    fn part_2(#[case] file: &str, #[case] expected: i32) {
        let result = run_for_file(2026, 1, "Part 2", file, get_least_common_ids_multiplied);
        assert_aoc!(result, expected)
    }
}
