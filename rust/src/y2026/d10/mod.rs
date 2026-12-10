mod icy_expanse;

#[cfg(test)]
mod tests {
    use crate::y2026::d10::icy_expanse::{get_minimum_moves, get_minimum_moves_all};
    use crate::{assert_aoc, run_for_group};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 48384)]
    #[case::input("input", 45237104640)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_group(2026, 10, "Part 1", file, get_minimum_moves);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample", 11424)]
    #[case::input("input", 949939200)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_group(2026, 10, "Part 1", file, get_minimum_moves_all);
        assert_aoc!(result, expected)
    }
}
