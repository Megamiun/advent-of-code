mod sprawling_warehouse;

#[cfg(test)]
mod tests {
    use crate::y2026::d11::sprawling_warehouse::{calculate};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 3545)]
    #[case::input("input", 1475537180)]
    fn part_1(#[case] file: &str, #[case] expected: i64) {
        let result = run_for_file(2026, 11, "Part 1", file, calculate);
        assert_aoc!(result, expected)
    }

    // #[rstest]
    // #[case::sample("sample", 35332647)]
    // #[case::input("input", 41211994)]
    // fn part_2(#[case] file: &str, #[case] expected: usize) {
    //     let result = run_for_file(2026, 11, "Part 2", file, get_sum_of_possible_outputs_unlimited);
    //     assert_aoc!(result, expected)
    // }
}
