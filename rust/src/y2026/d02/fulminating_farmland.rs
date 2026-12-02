use std::collections::HashMap;
use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap};

#[allow(dead_code)]
pub fn get_steps_num(lines: &[String]) -> usize {
    let path = "roygbv";
    let target_indices = get_indices(path);

    get_steps(lines)
        .iter().fold(1, |curr, next| {
        let step_index = curr % path.len();
        let target_index = target_indices[next];

        curr + if step_index < target_index {
            target_index - step_index
        } else {
            path.len() - step_index + target_index
        }
    }) - 1
}

#[allow(dead_code)]
pub fn get_biggest_path(lines: &[String]) -> usize {
    let path = "roygbv";
    let target_indices = get_indices(path);

    get_steps(lines)
        .iter().counts()
        .iter().sorted_by_key(|step| if target_indices[*step.0] == 1 { path.len() + 1 } else { target_indices[*step.0] })
        .rev()
        .fold(1, |curr, (next, amount)| {
            let step_index = curr % path.len();
            let target_index = target_indices[next];

            let max_jumps = (amount - 1) * path.len();
            let from_prev = if step_index < target_index {
                target_index - step_index
            } else {
                path.len() - step_index + target_index
            };

            curr + max_jumps + from_prev
        }) - 1
}

fn get_steps(lines: &[String]) -> Vec<char> {
    lines.iter()
        .flat_map(|line| line.chars())
        .collect_vec()
}

fn get_indices(path: &str) -> HashMap<char, usize, FxBuildHasher> {
    let mut data = FxHashMap::<char, usize>::default();

    path.char_indices()
        .for_each(|(i, c)| { data.insert(c, i + 1); });

    data
}