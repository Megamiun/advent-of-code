use std::ops::Range;
use std::str::Split;
use itertools::Itertools;
use num_traits::Saturating;
use Condition::{Gt, Lt, True};
use crate::y2026::d11::sprawling_warehouse::Instruction::{Add, Sub};
use crate::y2026::d11::sprawling_warehouse::Value::{Acc, Num};

#[derive(Copy, Clone, Debug)]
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

#[derive(Copy, Clone, Debug)]
enum Condition {
    Gt(Value, Value),
    Lt(Value, Value),
    True
}

impl Condition {
    fn is_satisfied(&self, acc: i64) -> bool {
        match self {
            Gt(lhs, rhs) => lhs.get_value(acc) > rhs.get_value(acc),
            Lt(lhs, rhs) => lhs.get_value(acc) < rhs.get_value(acc),
            True => true
        }
    }

    fn partition(&self) -> [Range<i64>; 2] {
        match self {
            Gt(_, Num(value)) | Gt(Num(value), _) => [i64::MIN..*value + 1, *value + 1..i64::MAX],
            Lt(_, Num(value)) | Lt(Num(value), _) => [*value..i64::MAX, i64::MIN..*value],
            _ => [i64::MAX..i64::MAX, i64::MIN..i64::MAX]
        }
    }
}

#[derive(Copy, Clone, Debug)]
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

    fn partition(&self) -> [Range<i64>; 2] {
        match self {
            Add(_, _, condition) => condition.partition(),
            Sub(_, _, condition) => condition.partition(),
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        if !self.is_satisfied(acc) {
            return acc
        }

        match self {
            Add(lhs, rhs, ..) => lhs.get_value(acc) + rhs.get_value(acc),
            Sub(lhs, rhs, ..) => lhs.get_value(acc) - rhs.get_value(acc)
        }
    }

    fn apply_reverse(&self, lhs: &Range<i64>) -> Vec<Range<i64>> {
        let fix = |range: Range<i64>| {
            if range.end < range.start {
                range.end + 1 .. range.start + 1
            } else {
                range.clone()
            }
        };

        let partitioned = self.partition();
        let transformed = [lhs.clone(), fix(self.revert(lhs.start).. self.revert(lhs.end))];

        let intersect = |lhs: &Range<i64>, rhs: &Range<i64>| {
            let [lhs, rhs] = [lhs, rhs].iter()
                .sorted_by_key(|a| a.start)
                .copied()
                .collect_array::<2>()
                .unwrap();

            if lhs.end <= rhs.start {
                None
            } else if rhs.end <= lhs.end {
                Some(rhs.start..rhs.end)
            } else {
                Some(rhs.start..lhs.end)
            }
        };

        partitioned.iter().zip(transformed.iter())
            .filter_map(|(a, b)| intersect(a, b))
            .collect_vec()
    }

    fn revert(&self, res: i64) -> i64 {
        match self {
            Add(lhs, rhs, ..) => match (lhs, rhs) {
                (Acc, Num(value)) | (Num(value), Acc) => res.saturating_sub(*value),
                _ => panic!("Acc should always be present once")
            },
            Sub(lhs, rhs, ..) => match (lhs, rhs) {
                (_, Num(value)) => res.saturating_add(*value),
                (Num(value), _) => (-res).saturating_add(*value),
                _ => panic!("Acc should always be present once")
            },
        }
    }
}

#[allow(dead_code)]
pub fn calculate(lines: &[String]) -> i64 {
    parse_instructions(lines)
        .iter().fold(2026, |acc, instruction| instruction.apply(acc))
}

#[allow(dead_code)]
pub fn get_possible_ids(lines: &[String]) -> usize {
    parse_instructions(lines)
        .iter().rev()
        .fold(vec![2026..2027], |acc, instruction| {
            let ranges = acc.iter()
                .flat_map(|res| instruction.apply_reverse(res))
                .sorted_by_key(|r| r.start)
                .collect_vec();

            ranges.iter().fold(vec![ranges[0].clone()], |acc, next| {
                let base = acc.iter().dropping_back(1);
                let last = acc.last().unwrap();
                if next.start <= last.end {
                    base.chain([&(last.start..next.end)]).cloned().collect_vec()
                } else {
                    base.chain([&last, next]).cloned().collect_vec()
                }
            })
        }).iter().flat_map(|range| range.clone()).count()
}

fn parse_instructions(lines: &[String]) -> Vec<Instruction> {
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
            "<" => Lt(lhs, rhs),
            _ => Gt(lhs, rhs),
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
