use crate::util::bounded::Bounded;
use crate::util::coordinates::{Diff, Index2D};
use crate::util::parse_num::parse_usize;
use itertools::Itertools;
use regex::Regex;
use std::collections::VecDeque;
use std::sync::LazyLock;

type GiftPositions = Vec<Index2D>;
type GiftPossibilities<'a> = Vec<&'a GiftPositions>;

struct Gift {
    orientations: Vec<Vec<Diff>>,
}

#[derive(Debug)]
struct Definition {
    size: (usize, usize),
    gift_amounts: Vec<usize>,
}

static NUM_FINDER: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\d+").unwrap());
static GIFT_SQUARE: Diff = Diff(2, 2);
static CENTER: Diff = Diff(1, 1);

#[allow(dead_code)]
pub fn get_possible_arrangements(lines: &[&[String]]) -> usize {
    let last_index = lines.len() - 1;
    let gifts = get_gifts(&lines[..last_index]);

    get_definitions(lines[last_index]).iter()
        .filter(|definition| is_satisfied(definition, &gifts))
        .count()
}

fn is_satisfied(definition: &Definition, gifts: &Vec<Gift>) -> bool {
    let map = Bounded::of_size(definition.size.0, definition.size.1, &false);

    let all_coords = map.get_all_coordinates().iter()
        .filter(|item| map.is_within(&(**item + GIFT_SQUARE).unwrap()))
        .copied().collect_vec();

    let gift_summaries = gifts.iter().zip(definition.gift_amounts.iter())
        .filter(|(_, amount)| **amount != 0)
        .sorted_by_key(|(_, amount)| *amount).rev()
        .map(|(gift, amount)| {
            let positions =
                all_coords.iter().flat_map(|start|
                    gift.orientations.iter().map(|orientation|
                        orientation.iter().filter_map(|coord| *start + coord).collect_vec())
            ).collect_vec();

            (positions, *amount)
        }).collect_vec();

    is_satisfied_by(&map, &gift_summaries)
}

fn is_satisfied_by(map: &Bounded<bool>, gifts: &[(Vec<GiftPositions>, usize)]) -> bool {
    if gifts.is_empty() {
        return true
    }

    let (gift, amount) = &gifts[0];
    let amount = *amount;

    let map = &mut map.clone();
    let gift_possibilities = &gift.iter()
        .filter(|item| !is_gift_invalid(map, item))
        .collect_vec();

    if gift_possibilities.len() == 0 {
        return false
    }

    let next_valid = gift_possibilities.iter().enumerate()
        .map(|(idx, lhs)|
            gift_possibilities.iter().enumerate().dropping(idx)
                .filter(|(_, rhs)| lhs.iter().all(|lhs_point| !rhs.contains(lhs_point)))
                .nth(0)
                .map(|(idx, _)| idx)
        ).collect_vec();

    let stack = &mut VecDeque::with_capacity(amount);
    stack.push_back(0);

    while !stack.is_empty() {
        let gift_position_idx = *stack.back().unwrap();
        let gift_position = gift_possibilities[gift_position_idx];

        if gift_possibilities.len() - gift_position_idx < amount - stack.len() || is_gift_invalid(map, gift_position) {
            update_stack(map, stack, gift_possibilities, false, &next_valid);
            continue
        }

        mark_positions(map, gift_position, true);

        if stack.len() == amount {
            if is_satisfied_by(map, &gifts[1..]) {
                return true
            }
            update_stack(map, stack, gift_possibilities, true, &next_valid);
            continue
        }

        if let Some(next) = next_valid[gift_position_idx] {
            stack.push_back(next)
        }
    }

    false
}

fn update_stack(map: &mut Bounded<bool>, stack: &mut VecDeque<usize>, gift_possibilities: &GiftPossibilities, written: bool, next_valid: &Vec<Option<usize>>) {
    if stack.is_empty() {
        return
    }

    let gift_position_idx = stack.pop_back().unwrap();

    if written {
        mark_positions(map, gift_possibilities[gift_position_idx], false);
    }

    let next_gift_position_idx = gift_position_idx + 1;
    if next_gift_position_idx < gift_possibilities.len() {
        stack.push_back(next_gift_position_idx);
        return
    }

    update_stack(map, stack, gift_possibilities, true, next_valid);
}

fn is_gift_invalid(map: &mut Bounded<bool>, points: &GiftPositions) -> bool {
    points.iter().any(|coord| map[coord])
}

fn mark_positions(map: &mut Bounded<bool>, positions: &GiftPositions, state: bool) {
    positions.iter().for_each(|coord| map[&coord] = state);
}

fn get_definitions(lines: &[String]) -> Vec<Definition> {
    lines.iter().map(|line| {
        let matches = NUM_FINDER.find_iter(line).collect_vec();

        Definition {
            size: (
                parse_usize(matches[0].as_str()),
                parse_usize(matches[1].as_str())
            ),
            gift_amounts: matches[2..].iter()
                .map(|item| parse_usize(item.as_str()))
                .collect_vec()
        }
    }).collect_vec()
}

fn get_gifts(groups: &[&[String]]) -> Vec<Gift> {
    groups.iter().map(|group| {
        let main_orientation = (0..3).flat_map(|y| {
            let line = &group[y + 1];
            (0..3).filter_map(|x| {
                match line.chars().nth(x).unwrap() {
                    '#' => Some(Diff(x as i32, y as i32)),
                    _ => None,
                }
            }).collect_vec()
        }).sorted().collect_vec();

        let rotation1 = rotate(&main_orientation);
        let rotation2 = rotate(&rotation1);
        let rotation3 = rotate(&rotation2);

        let orientations = vec![main_orientation, rotation1, rotation2, rotation3]
            .iter().unique().cloned()
            .collect_vec();

        Gift { orientations }
    }).collect_vec()
}

fn rotate(points: &Vec<Diff>) -> Vec<Diff> {
    points.iter()
        .map(|point| CENTER + Diff(-(1 - point.1), 1 - point.0))
        .sorted().collect_vec()
}
