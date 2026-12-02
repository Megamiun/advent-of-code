mod fulminating_farmland;

#[cfg(test)]
mod tests {
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;
    use crate::y2026::d02::fulminating_farmland::{get_steps_num, get_biggest_path};

    #[rstest]
    #[case::sample("sample", 16)]
    #[case::input("input", 3457)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 2, "Part 1", file, get_steps_num);
        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample-2", 32)]
    #[case::input("input", 5581)]
    fn part_2(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 2, "Part 2", file, get_biggest_path);
        assert_aoc!(result, expected)
    }
}
