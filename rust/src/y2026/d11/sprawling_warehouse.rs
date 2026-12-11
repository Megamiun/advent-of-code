use std::str::Split;
use itertools::Itertools;
use Condition::{Gte, Lte, True};
use crate::y2026::d11::sprawling_warehouse::Instruction::{Add, Sub};
use crate::y2026::d11::sprawling_warehouse::Value::{Acc, Num};

#[derive(Copy, Clone)]
enum Value {
    Acc,
    Num(i64),
}

impl Value {
    fn get_value(&self, acc: i64) -> i64 {
        match self {
            Acc => acc,
            Num(value) => *value
        }
    }
}

#[derive(Copy, Clone)]
enum Condition {
    Gte(Value, Value),
    Lte(Value, Value),
    True
}

impl Condition {
    fn is_satisfied(&self, acc: i64) -> bool {
        match self {
            Gte(lhs, rhs) => lhs.get_value(acc) > rhs.get_value(acc),
            Lte(lhs, rhs) => lhs.get_value(acc) < rhs.get_value(acc),
            True => true
        }
    }
}

#[derive(Copy, Clone)]
enum Instruction {
    Add(Value, Value, Condition),
    Sub(Value, Value, Condition),
}

impl Instruction {
    fn is_satisfied(&self, acc: i64) -> bool {
        match self {
            Add(_, _, condition) => condition.is_satisfied(acc),
            Sub(_, _, condition) => condition.is_satisfied(acc),
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        if !self.is_satisfied(acc) {
            return acc
        }

        match self {
            Add(lhs, rhs, condition) => lhs.get_value(acc) + rhs.get_value(acc),
            Sub(lhs, rhs, condition) => lhs.get_value(acc) - rhs.get_value(acc)
        }
    }
}

#[allow(dead_code)]
pub fn calculate(lines: &[String]) -> i64 {
    parse_Instructions(lines)
        .iter().fold(2026, |acc, instruction| instruction.apply(acc))
}

// #[allow(dead_code)]
// pub fn get_sum_of_possible_outputs_unlimited(lines: &[String]) -> i64 {
//     get_possible_unlimited(&parse_buttons(lines)).iter().sum()
// }

fn parse_Instructions(lines: &[String]) -> Vec<Instruction> {
    lines.iter().map(|line| {
        let mut line_tokens = line.split(" ").dropping(2);

        let lhs = parse_value(line_tokens.next().unwrap());
        let operation = line_tokens.next().unwrap();
        let rhs = parse_value(line_tokens.next().unwrap());

        let condition = parse_condition(&mut line_tokens);

        match operation {
            "+" => Add(lhs, rhs, condition),
            _ => Sub(lhs, rhs, condition),
        }
    }).collect_vec()
}

fn parse_condition(line_tokens: &mut Split<&str>) -> Condition {
    if line_tokens.next().is_some() {
        let lhs = parse_value(line_tokens.next().unwrap());
        let operation = line_tokens.next().unwrap();
        let rhs = parse_value(line_tokens.next().unwrap());

        match operation {
            "<" => Lte(lhs, rhs),
            _ => Gte(lhs, rhs),
        }
    } else {
        True
    }
}

fn parse_value(value: &str) -> Value {
    match value {
        "acc" => Acc,
        _ => Num(value.parse().unwrap()),
    }
}
