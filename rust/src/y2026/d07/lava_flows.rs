use std::collections::HashMap;
use crate::util::coordinates::{Diff, Index2D};
use crate::util::parse_num::{parse_i32, parse_usize};
use crate::y2026::d07::lava_flows::Rule::{At, Delta, Halfway};
use itertools::Itertools;
use regex::Regex;
use rustc_hash::{FxBuildHasher, FxHashMap};
use std::sync::LazyLock;
use num_traits::{FromPrimitive, ToPrimitive};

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
    fn get_point(&self) -> &String {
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
    let Index2D(x, y) = get_position_matrix(&parse(lines), &goal);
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

const EPSILON: f64 = 1E-9;

fn get_position_matrix(rules: &Vec<Rule>, goal: &String) -> Index2D {
    let names = rules.iter().flat_map(|rule| match rule {
        At { point, .. } => vec![point],
        Delta { from, point, .. } => vec![from, point],
        Halfway { from, point, to } => vec!{from, to, point}
    }).unique().enumerate().map(|(idx, name)| (name, idx));

    let name_indices = &FxHashMap::from_iter(names);

    let matrix_x = &mut create_matrix(rules, name_indices, |d| d.0);
    let x_values = solve_matrix(matrix_x, name_indices);

    let matrix_y = &mut create_matrix(rules, name_indices, |d| d.1);
    let y_values = solve_matrix(matrix_y, name_indices);

    Index2D(
        usize::from_f64(x_values[goal]).unwrap(),
        usize::from_f64(y_values[goal]).unwrap()
    )
}

fn create_matrix(rules: &Vec<Rule>, name_indices: &HashMap<&String, usize, FxBuildHasher>, get_axis: fn(&Diff) -> i32) -> Vec<Vec<f64>> {
    rules.iter().map(|rule| {
        let mut row = vec![0f64; name_indices.len() + 1];
        match rule {
            At { point, position } => {
                row[name_indices[point]] = 1.0;
                row[name_indices.len()] = get_axis(&position.as_diff()).to_f64().unwrap();
            },
            Delta { from, point, diff } => {
                row[name_indices[point]] = 1.0;
                row[name_indices[from]] = -1.0;
                row[name_indices.len()] = get_axis(diff).to_f64().unwrap();
            },
            Halfway { from, point, to } => {
                row[name_indices[point]] = 2.0;
                row[name_indices[from]] = -1.0;
                row[name_indices[to]] = -1.0;
            }
        }
        row
    }).collect_vec()
}

fn solve_matrix(matrix: &mut Vec<Vec<f64>>, name_indices: &FxHashMap<&String, usize>) -> HashMap<String, f64, FxBuildHasher> {
    let mut pivots = FxHashMap::default();
    let mut pivot_row = 0;
    for (name, &col_idx) in name_indices.iter().sorted_by_key(|(_, idx)| *idx) {
        if pivot_row == matrix.len() {
            break
        }

        let row_idx = pivot_row + matrix[pivot_row..].iter()
            .position_max_by(|lhs, rhs| lhs[col_idx].abs().total_cmp(&rhs[col_idx].abs()))
            .unwrap();

        if matrix[row_idx][col_idx].abs() < EPSILON {
            continue;
        }

        if row_idx != pivot_row {
            matrix.swap(row_idx, pivot_row);
        }

        let (above, rest) = matrix.split_at_mut(pivot_row);
        let (pivot, below) = rest.split_first_mut().unwrap();

        let rate = pivot[col_idx];

        for value in pivot.iter_mut() {
            *value = *value / rate
        };

        for row_to_reduct in above.iter_mut().chain(below) {
            let sub = row_to_reduct[col_idx];
            if sub.abs() < EPSILON {
                continue
            }

            for (col_num, value) in row_to_reduct.iter_mut().enumerate() {
                *value = *value - (sub * pivot[col_num])
            }
        }

        pivots.insert(name.clone(), pivot_row);
        pivot_row += 1;
    };

    FxHashMap::from_iter(
        pivots.iter().map(|(name, pos)|
            ((*name).clone(), matrix[*pos][name_indices.len()])
        )
    )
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
