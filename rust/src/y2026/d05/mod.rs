mod rhythmic_factory;

#[cfg(test)]
mod tests {
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;
    use crate::y2026::d05::rhythmic_factory::{get_sum_of_possible_outputs, get_sum_of_possible_outputs_unlimited};

    #[rstest]
    #[case::sample("sample", 24710)]
    #[case::input("input", 0)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 5, "Part 1", file, get_sum_of_possible_outputs);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample-2", 35332647)]
    #[case::input("input", 0)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 5, "Part 2", file, get_sum_of_possible_outputs_unlimited);
        assert_aoc!(result, expected)
    }
}
