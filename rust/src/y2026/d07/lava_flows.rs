use crate::util::coordinates::{Diff, Index2D};
use crate::util::parse_num::{parse_i32, parse_usize};
use crate::y2026::d07::lava_flows::Rule::{At, Delta, Halfway};
use itertools::Itertools;
use regex::Regex;
use rustc_hash::FxHashMap;
use std::sync::LazyLock;

static AT_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("(\\w+) is at (\\d+),(\\d+)").unwrap());
static DIFF_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("(\\w+) is ([+-]\\d+),([+-]\\d+) from (\\w+)").unwrap());
static HALFWAY_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("(\\w+) is between (\\w+) and (\\w+)").unwrap());

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Rule {
    At { point: String, position: Index2D },
    Delta { point: String, diff: Diff, from: String },
    Halfway { point: String, from: String, to: String },
}

impl Rule {
    fn get_point(self: &Rule) -> &String {
        match self {
            At { point, .. } => point,
            Delta { point, .. } => point,
            Halfway { point, .. } => point
        }
    }
}

#[allow(dead_code)]
pub fn get_position_of(lines: &[String], goal: String) -> String {
    let Index2D(x, y) = get_position(&parse(lines), &goal);
    format!("{},{}", x, y)
}

#[allow(dead_code)]
pub fn get_position_of_complex(lines: &[String], goal: String) -> String {
    let content = &mut FxHashMap::default();

    calculate_positions(&parse(lines), content);

    let Index2D(x, y) = content[&goal];
    format!("{},{}", x, y)
}

fn get_position(rules: &Vec<Rule>, goal: &str) -> Index2D {
    rules.iter()
        .filter(|&rule| rule.get_point() == goal)
        .map(|rule| { 
            match rule {
                At { position, .. } => position.clone(),
                Delta { from, diff, .. } => (get_position(rules, &from) + diff).unwrap(),
                Halfway { from, to, .. } => {
                    let Index2D(x_from, y_from) = get_position(rules, &from);
                    let Index2D(x_to, y_to) = get_position(rules, &to);
                    Index2D((x_from + x_to) / 2, (y_from + y_to) / 2)
                }
            }
        }).nth(0).unwrap()
}

fn calculate_positions(rules: &Vec<Rule>, positions: &mut FxHashMap<String, Index2D>) {
    // println!("{:?}", positions.iter().map(|k| k.0));
    // println!("{:?}", rules);
    let at_rules = rules.iter()
        .filter(|rule| matches!(rule, At { .. }))
        .cloned()
        .collect_vec();

    if !at_rules.is_empty() {
        println!("{:?}", at_rules);
        for rule in &at_rules[..] {
            if let At { point, position } = rule {
                positions.insert(point.clone(), *position);
            }
        }

        calculate_positions(&rules.iter().filter(|&rule| !at_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let halfway_point_rules = rules.iter()
        .filter(|rule| matches!(rule, Halfway { from, to, .. } if positions.contains_key(from) && positions.contains_key(to)))
        .cloned()
        .collect_vec();

    if !halfway_point_rules.is_empty() {
        println!("{:?}", halfway_point_rules);
        for rule in &halfway_point_rules[..] {
            if let Halfway { from, to, point } = rule {
                positions.insert(point.clone(), (positions[from] + positions[to]) / 2);
            }
        }

        calculate_positions(&rules.iter().filter(|rule| !halfway_point_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let halfway_from_rules = rules.iter()
        .filter(|rule| matches!(rule, Halfway { to, point, .. } if positions.contains_key(point) && positions.contains_key(to)))
        .cloned()
        .collect_vec();

    if !halfway_from_rules.is_empty() {
        println!("{:?}", halfway_from_rules);
        for rule in &halfway_from_rules[..] {
            if let Halfway { from, to, point } = rule {
                let base = positions[point];
                let diff = base - positions[to];
                positions.insert(from.clone(), (base + diff).unwrap());
            }
        }

        calculate_positions(&rules.iter().filter(|rule| !halfway_from_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let halfway_to_rules = rules.iter()
        .filter(|rule| matches!(rule, Halfway { from, point, .. } if positions.contains_key(point) && positions.contains_key(from)))
        .cloned()
        .collect_vec();

    if !halfway_to_rules.is_empty() {
        println!("{:?}", halfway_to_rules);
        for rule in &halfway_to_rules[..] {
            if let Halfway { from, to, point } = rule {
                let base = positions[point];
                let diff = base - positions[from];
                positions.insert(to.clone(), (base + diff).unwrap());
            }
        }

        calculate_positions(&rules.iter().filter(|rule| !halfway_to_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let delta_point_rules = rules.iter()
        .filter(|rule| matches!(rule, Delta { from, .. } if positions.contains_key(from)))
        .cloned()
        .collect_vec();

    if !delta_point_rules.is_empty() {
        println!("{:?}", delta_point_rules);
        for rule in &delta_point_rules[..] {
            if let Delta { from, diff, point } = rule {
                positions.insert(point.clone(), (positions[from] + diff).unwrap());
            }
        }

        calculate_positions(&rules.iter().filter(|rule| !delta_point_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let delta_from_rules = rules.iter()
        .filter(|rule| matches!(rule, Delta { point, .. } if positions.contains_key(point)))
        .cloned()
        .collect_vec();

    if !delta_from_rules.is_empty() {
        println!("{:?}", delta_from_rules);
        for rule in &delta_from_rules[..] {
            if let Delta { from, diff, point } = rule {
                positions.insert(from.clone(), (positions[point] - diff).unwrap());
            }
        }

        calculate_positions(&rules.iter().filter(|rule| !delta_from_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    let halfway_rules = rules.iter()
        .filter(|rule| matches!(rule, Halfway { .. } ))
        .collect_vec();

    let paths = halfway_rules.iter().enumerate()
        .flat_map(|(idx, rule_lhs)|
            halfway_rules.iter().dropping(idx).map(|rule_rhs| (*rule_lhs, *rule_rhs))
        ).filter_map(|(rule_lhs, rule_rhs)| {
            if let Halfway { from: from_lhs, to: to_lhs, point: point_lhs } = rule_lhs {
                if let Halfway { from: from_rhs, to: to_rhs, point: point_rhs } = rule_rhs {
                    if to_lhs == point_rhs {
                        if point_lhs == to_rhs {
                            return Some(([from_lhs, point_lhs, point_rhs, from_rhs] , [rule_lhs, rule_rhs]))
                        } else if point_lhs == from_rhs {
                            return Some(([from_lhs, point_lhs, point_rhs, to_rhs] , [rule_lhs, rule_rhs]))
                        }
                    } else if from_lhs == point_rhs {
                        if point_lhs == to_rhs {
                            return Some(([to_lhs, point_lhs, point_rhs, from_rhs] , [rule_lhs, rule_rhs]))
                        } else if point_lhs == from_rhs {
                            return Some(([to_lhs, point_lhs, point_rhs, to_rhs] , [rule_lhs, rule_rhs]))
                        }
                    }
                }
            };
            None
        }).filter(|(path, _)| positions.contains_key(path[0]) && positions.contains_key(path[3]))
        .collect_vec();

    if !paths.is_empty() {
        println!("{:?}", paths);
        for (path, _) in &paths[..] {
            let base = positions[path[0]];
            let diff: Diff = (positions[path[3]] - base) / 3;
            let diff2: Diff = diff * 2;
            positions.insert(path[1].clone(), (base + diff).unwrap());
            positions.insert(path[2].clone(), (base + diff2).unwrap());
        }

        let used_rules = paths.iter().flat_map(|a| a.1.clone()).collect_vec();
        calculate_positions(&rules.iter().filter(|rule| !used_rules.contains(rule)).cloned().collect_vec(), positions);
        return
    }

    println!("{:?}", positions);
    println!("{:?}", rules);
}

fn parse(lines: &[String]) -> Vec<Rule> {
    lines.iter().flat_map(|line|
        AT_FINDER.captures_iter(line).map(|cap|
            At {
                point: cap.get(1).unwrap().as_str().to_string(),
                position: Index2D(
                    cap.get(2).map(|m| parse_usize(m.as_str())).unwrap(),
                    cap.get(3).map(|m| parse_usize(m.as_str())).unwrap()
                )
            }
        ).chain(DIFF_FINDER.captures_iter(line).map(|cap|
            Delta {
                point: cap.get(1).unwrap().as_str().to_string(),
                diff: Diff(
                    cap.get(2).map(|m| parse_i32(m.as_str())).unwrap(),
                    cap.get(3).map(|m| parse_i32(m.as_str())).unwrap()
                ),
                from: cap.get(4).unwrap().as_str().to_string()
            }
        ).chain(HALFWAY_FINDER.captures_iter(line).map(|cap|
            Halfway {
                point: cap.get(1).unwrap().as_str().to_string(),
                from: cap.get(2).unwrap().as_str().to_string(),
                to: cap.get(3).unwrap().as_str().to_string()
            }
        )))
    ).collect_vec()
}
