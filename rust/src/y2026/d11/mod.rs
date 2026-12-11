mod sprawling_warehouse;

#[cfg(test)]
mod tests {
    use crate::y2026::d11::sprawling_warehouse::{calculate, get_possible_ids};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 3545)]
    #[case::input("input", 1475537180)]
    fn part_1(#[case] file: &str, #[case] expected: i64) {
        let result = run_for_file(2026, 11, "Part 1", file, calculate);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample", 40)]
    #[case::input("input", 126348086870458)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 11, "Part 2", file, get_possible_ids);
        assert_aoc!(result, expected)
    }
}
