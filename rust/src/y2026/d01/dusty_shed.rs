use crate::util::parse_num::parse_i32;
use itertools::Itertools;

#[allow(dead_code)]
pub fn get_most_common_ids_multiplied(lines: &[String]) -> i32 {
    get_ids(lines).iter()
        .counts_by(|line| *line)
        .iter()
        .sorted_by_key(|group| group.1)
        .rev()
        .take(3)
        .fold(1, |acc, group| acc * group.0)
}

#[allow(dead_code)]
pub fn get_least_common_ids_multiplied(lines: &[String]) -> i32 {
    get_ids(lines).iter()
        .counts_by(|line| *line)
        .iter()
        .sorted_by_key(|group| group.1)
        .take(3)
        .fold(1, |acc, group| acc * group.0)
}

fn get_ids(lines: &[String]) -> Vec<i32> {
    lines.iter()
        .map(|line| parse_i32(line))
        .collect_vec()
}
