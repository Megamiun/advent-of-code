use crate::util::parse_num::parse_usize;
use crate::y2026::d05::rhythmic_factory::Button::{Append, Bksp, Div, Map, Mult, Oct};
use itertools::Itertools;
use regex::Regex;
use rustc_hash::FxHashSet;
use std::collections::VecDeque;
use std::sync::LazyLock;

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

impl Button {
    fn apply(self: &Button, current: usize) -> usize {
        match self {
            Append(num) => current * 10 + num,
            Mult(num) => current * num,
            Div(num) => current / num,
            Map(from, to) => parse_usize(&current.to_string().replace(from, to)),
            Oct => parse_usize(&format!("{:o}", current)),
            Bksp => current / 10
        }
    }
}

#[allow(dead_code)]
pub fn get_sum_of_possible_outputs(lines: &[String]) -> usize {
    get_possible(&parse_buttons(lines), 0, 3).iter().unique().sum()
}

#[allow(dead_code)]
pub fn get_sum_of_possible_outputs_unlimited(lines: &[String]) -> usize {
    get_possible_unlimited(&parse_buttons(lines)).iter().sum()
}

fn get_possible(buttons: &Vec<Button>, current: usize, remaining: usize) -> Vec<usize> {
    if remaining == 0 {
        return vec![current];
    }

    buttons.iter()
        .filter(|button| current != 0 || matches!(button, Append(_)) || matches!(button, Map(_, _)))
        .flat_map(|button| get_possible(buttons, button.apply(current), remaining - 1))
        .chain([current]).collect()
}

fn get_possible_unlimited(buttons: &Vec<Button>) -> FxHashSet<usize> {
    let mut to_visit = VecDeque::new();
    let mut visited = FxHashSet::default();

    to_visit.push_back(0);

    while to_visit.len() > 0 {
        let current = to_visit.pop_front().unwrap();
        if current > 9999 || !visited.insert(current) {
            continue;
        }

        for button in buttons {
            if current != 0 || matches!(button, Append(_)) || matches!(button, Map(_, _)) {
                to_visit.push_front(button.apply(current))
            }
        }
    }

    visited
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
