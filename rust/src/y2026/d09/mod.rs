mod peaceful_parlor;

#[cfg(test)]
mod tests {
    use crate::y2026::d09::peaceful_parlor::{get_complete_cost, get_trivial_cost};
    use crate::{assert_aoc, run_for_file};
    use rstest::rstest;

    #[rstest]
    #[case::sample("sample", 50104)]
    #[case::sample("sample-2", 1853455)]
    #[case::input("input", 7925609561)]
    fn part_1(#[case] file: &str, #[case] expected: usize) {
        let result = run_for_file(2026, 9, "Part 1", file, get_trivial_cost);
        assert_aoc!(result, expected)
    }

    // #[rstest]
    // #[case::sample("sample-2", 2663193)]
    // #[case::input("input", usize::MAX)]
    // fn part_2(#[case] file: &str, #[case] expected: usize) {
    //     let result = run_for_file(2026, 9, "Part 2", file, get_complete_cost);
    //     assert_aoc!(result, expected)
    // }
}
