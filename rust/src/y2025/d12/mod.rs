mod christmas_tree_farm;

#[cfg(test)]
mod tests {
    use crate::y2025::d12::christmas_tree_farm::get_possible_arrangements;
    use crate::{assert_aoc, run_for_group};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 2)]
    #[case::input("input-test", 428)]
    // #[case::input("input", 428)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_group(2025, 12, "Part 1", file, get_possible_arrangements);
        assert_aoc!(result, expected)
    }
}
