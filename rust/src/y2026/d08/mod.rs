mod word_pass;

#[cfg(test)]
mod tests {
    use crate::y2026::d08::word_pass::get_password_math;
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", "dceacbed")]
    #[case::input("input", "vvbgdvckbqrdkvcq")]
    fn part_1(#[case] file: &str, #[case] expected: String) {
        let result = run_for_file(2026, 8, "Part 1", file, |lines|
            get_password_math(lines, 0));

        assert_aoc!(result, expected)
    }

    #[rstest]
    #[case::sample("sample", "edebcaac")]
    #[case::input("input", "cqrkdgbvdgbvcqqb")]
    fn part_2(#[case] file: &str, #[case] expected: String) {
        let result = run_for_file(2026, 8, "Part 1", file, |lines|
            get_password_math(lines, 100000000000000));

        assert_aoc!(result, expected)
    }
}
