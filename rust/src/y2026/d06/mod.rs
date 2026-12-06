mod obscured_airfield;

#[cfg(test)]
mod tests {
    use crate::y2026::d06::obscured_airfield::{get_center, pt2};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 6)]
    #[case::input("input", 1594)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 6, "Part 1", file, get_center);
        assert_aoc!(result, expected)
    }

    // #[rstest]
    // #[case::sample("sample", 0)]
    // #[case::input("input", 0)]
    // fn part_2(#[case] file: &str, #[case] expected: usize) {
    //     let result = run_for_file(2026, 6, "Part 2", file, pt2);
    //     assert_aoc!(result, expected)
    // }
}
