use crate::util::bounded::Bounded;
use crate::util::collections::key_indexed::key_priority_queue::KeyPriorityQueue;
use crate::util::coordinates::Index2D;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use crate::util::collections::key_indexed::key_clone_priority_queue::KeyClonePriorityQueue;
use crate::util::direction::Direction;

#[allow(dead_code)]
pub fn get_minimum_moves(lines: &[&[String]]) -> usize {
    parse(lines).iter().fold(1, |acc, map| acc * get_minimum_steps(map))
}

#[allow(dead_code)]
pub fn get_minimum_moves_all(lines: &[&[String]]) -> usize {
    parse(lines).iter().fold(1, |acc, map| acc * get_minimum_steps_all(map))
}

fn get_minimum_steps(map: &Bounded<char>) -> usize {
    map.get_all_coordinates_with_content_iter()
        .filter(|&(_, c)| *c == '@')
        .fold(0, |acc, (robot, _)| acc + map.get_min_path_for_exit(robot))
}

fn get_minimum_steps_all(map: &Bounded<char>) -> usize {
    let robots = map.get_all_coordinates_with_content_iter()
        .filter(|&(_, c)| *c == '@')
        .map(|(robot, _)| robot)
        .collect_vec();

    map.get_min_path_for_all_exits(&robots)
}

impl Bounded<char> {
    fn get_min_path_for_exit(&self, robot: Index2D) -> usize {
        let mut visited = FxHashSet::default();
        let mut to_visit = KeyPriorityQueue::new();

        to_visit.push(&(robot, 0));

        while !to_visit.is_empty() {
            let (curr, distance) = to_visit.pop().unwrap();
            if visited.contains(&curr) {
                continue;
            }

            visited.insert(curr);

            for (adj, content) in self.find_adjacent_with_content(&curr) {
                if *content == 'S' {
                    return distance + 1
                }

                if *content == '.' || *content == '@' {
                    to_visit.push(&(adj, distance + 1));
                }
            }
        }

        panic!("Shelter not found")
    }

    fn get_min_path_for_all_exits(&self, robots: &[Index2D]) -> usize {
        let mut visited = FxHashSet::default();
        let mut to_visit = KeyClonePriorityQueue::new();

        to_visit.push(&(0, robots.to_vec()));

        while !to_visit.is_empty() {
            let (distance, robot_positions) = to_visit.pop().unwrap().clone();
            let positions = &robot_positions.clone();
            if visited.contains(&robot_positions) {
                continue;
            }

            visited.insert(robot_positions);

            let next = Direction::DIR_VALUES.iter().map(|dir|
                positions.clone().iter()
                    .map(|position| (position, position + dir))
                    .map(|(old, new)| new.filter(|pos| self[pos] != '#').unwrap_or(*old))
                    .collect_vec()
            ).collect_vec();

            for next_positions in next {
                if next_positions.iter().zip(positions.iter()).all(|(lhs, rhs)| *lhs == *rhs) {
                    continue
                }

                if next_positions.iter().all(|pos| self[pos] == 'S') {
                    return distance + 1
                }

                to_visit.push(&(distance + 1, next_positions.clone()));
            }
        }

        panic!("Shelter not found")
    }
}

fn parse(lines: &[&[String]]) -> Vec<Bounded<char>> {
    lines.iter().map(|lines| Bounded::from(*lines)).collect_vec()
}
