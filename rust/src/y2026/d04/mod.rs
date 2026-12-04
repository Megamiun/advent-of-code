mod perilous_pier;

#[cfg(test)]
mod tests {
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;
    use crate::y2026::d04::perilous_pier::{get_sum_of_complete_costs, get_sum_of_costs};

    #[rstest]
    #[case::sample("sample", 16)]
    #[case::input("input", 8029)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 4, "Part 1", file, get_sum_of_costs);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample-2", 16)]
    #[case::input("input", 1605)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 4, "Part 2", file, get_sum_of_complete_costs);
        assert_aoc!(result, expected)
    }
}
