use std::collections::VecDeque;
use itertools::Itertools;

#[allow(dead_code)]
pub fn get_password(lines: &[String], delta: usize) -> String {
    let (seed, start, length) = parse_params(lines);

    discover_password(&seed.chars().collect_vec(), delta + start - 1, length, 1)
}

fn discover_password(fragment: &Vec<char>, remaining: usize, length: usize, step: usize) -> String {
    if fragment.len() > remaining + length {
        return fragment[remaining..remaining + length].iter().join("");
    }

    if remaining == 0 {
        let mut joining_step = step;
        let mut joining_start = 0;
        let mut joining = fragment.clone();

        while joining.len() < length {
            let replicated = &joining[joining_start..joining_start + joining_step];
            joining = joining.iter().chain(replicated.iter().rev()).copied().collect_vec();

            joining_start += 1;
            joining_step += 1;
        }

        return joining.iter().take(length).join("");
    }

    let head = &fragment[..step];
    let tail = &fragment[1..];
    let next = tail.iter().chain(head.iter().rev()).copied().collect_vec();

    discover_password(&next, remaining - 1, length, step + 1)
}

fn parse_params(lines: &[String]) -> (String, usize, usize) {
    (
        lines[0].splitn(2, ": ").nth(1).unwrap().to_string(),
        lines[1].splitn(2, ": ").nth(1).unwrap().parse().unwrap(),
        lines[2].splitn(2, ": ").nth(1).unwrap().parse().unwrap()
    )
}
