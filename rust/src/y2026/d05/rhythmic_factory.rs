use std::sync::LazyLock;
use derive_more::Display;
use itertools::Itertools;
use regex::Regex;
use crate::util::parse_num::parse_usize;
use crate::y2026::d05::rhythmic_factory::Button::{Append, Bksp, Div, Map, Mult, Oct};

static APPEND_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\[(\\d+)]").unwrap());
static MULT_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\*(\\d+)").unwrap());
static DIV_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("/(\\d+)]").unwrap());
static MAP_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("(\\d+)->(\\d+)").unwrap());
static OCT_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("oct").unwrap());
static BKSP_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("bksp").unwrap());


#[derive(Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Map(String, String),
    Oct,
    Bksp
}

#[allow(dead_code)]
pub fn get_sum_of_possible_outputs(lines: &[String]) -> usize {
    let buttons = parse_buttons(lines);

    get_possible(&buttons, 0, 3).iter().unique().sum()
}

#[allow(dead_code)]
pub fn get_sum_of_possible_outputs_unlimited(lines: &[String]) -> usize {
    0
}

fn get_possible(buttons: &Vec<Button>, current: usize, remaining: usize) -> Vec<usize> {
    if remaining == 0 {
        return vec![current];
    }

    buttons.into_iter()
        .filter(|button| current != 0 || matches!(button, Append(_)) || matches!(button, Map(_, _)))
        .flat_map(|button| match button {
            Append(num) => get_possible(buttons,current * 10 + num, remaining - 1),
            Mult(num) => get_possible(buttons,current * num, remaining - 1),
            Div(num) => get_possible(buttons,current / num, remaining - 1),
            Map(from, to) => get_possible(buttons, parse_usize(&current.to_string().replace(from, to)), remaining - 1),
            Oct => get_possible(buttons, parse_usize(&format!("{:o}", current)), remaining - 1),
            Bksp => get_possible(buttons, current / 10, remaining - 1)
        }).chain([current]).collect()
}

#[allow(dead_code)]
pub fn get_sum_of_complete_costs(lines: &[String]) -> usize {0
}

fn parse_buttons(lines: &[String]) -> Vec<Button> {
    lines.iter().flat_map(|line|
            OCT_FINDER.captures_iter(line).map(|_| Oct)
                .chain(BKSP_FINDER.captures_iter(line).map(|_| Bksp))
                .chain(APPEND_FINDER.captures_iter(line).map(|cap| Append(cap.get(1).map(|g| g.as_str().parse::<usize>().unwrap()).unwrap())))
                .chain(MULT_FINDER.captures_iter(line).map(|cap| Mult(cap.get(1).map(|g| g.as_str().parse::<usize>().unwrap()).unwrap())))
                .chain(DIV_FINDER.captures_iter(line).map(|cap| Div(cap.get(1).map(|g| g.as_str().parse::<usize>().unwrap()).unwrap())))
                .chain(
                    MAP_FINDER.captures_iter(line).map(|cap| Map(
                        cap.get(1).map(|g| g.as_str().to_string()).unwrap(),
                        cap.get(2).map(|g| g.as_str().to_string()).unwrap())
                    )
                )
    ).collect_vec()
}
