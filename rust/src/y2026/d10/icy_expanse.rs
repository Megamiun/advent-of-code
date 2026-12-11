use crate::util::bounded::Bounded;
use crate::util::collections::key_indexed::key_clone_priority_queue::KeyClonePriorityQueue;
use crate::util::coordinates::Index2D;
use crate::util::direction::Direction;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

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
        let mut to_visit = VecDeque::new();

        to_visit.push_back((robot, 0));

        while !to_visit.is_empty() {
            let (curr, distance) = to_visit.pop_front().unwrap();
            if !visited.insert(curr) {
                continue;
            }

            for (adj, content) in self.find_adjacent_with_content(&curr) {
                if *content == 'S' {
                    return distance + 1
                }

                if *content == '.' || *content == '@' {
                    to_visit.push_back((adj, distance + 1));
                }
            }
        }

        panic!("Shelter not found")
    }

    fn get_min_path_for_all_exits(&self, robots: &[Index2D]) -> usize {
        let mut visited = FxHashSet::default();
        let mut to_visit = KeyClonePriorityQueue::new();

        to_visit.push(&(0, (0, robots.to_vec())));

        let distance_map = self.precalculate_distances();

        while !to_visit.is_empty() {
            let (_, (distance, robot_positions)) = to_visit.pop().unwrap();

            if !visited.insert(self.get_key(&robot_positions)) {
                continue;
            }

            let new_distance = distance + 1;
            for dir in Direction::DIR_VALUES {
                let next_positions =
                    robot_positions.iter()
                        .map(|position| (position, position + dir))
                        .map(|(old, new)| new.filter(|pos| self[pos] != '#').unwrap_or(*old))
                        .collect_vec();

                if next_positions.iter().all(|pos| self[pos] == 'S') {
                    return new_distance
                }

                let remaining = next_positions.iter()
                    .flat_map(|pos| distance_map[pos])
                    .max().unwrap();

                to_visit.push(&(new_distance + remaining, (new_distance, next_positions)));
            }
        }

        panic!("Shelter not found")
    }

    fn precalculate_distances(&self) -> Bounded<Option<usize>> {
        let mut to_visit = VecDeque::new();
        let mut distance_map = self.map(|_| None);

        self.find_all_iter(&'S')
            .for_each(|coord| to_visit.push_back((coord, 0)));

        while !to_visit.is_empty() {
            let (curr, distance) = to_visit.pop_front().unwrap();
            distance_map[&curr] = Some(distance);

            for adj in self.find_adjacent_iter(&curr) {
                if distance_map[&adj].is_none() && self[&adj] != '#' {
                    to_visit.push_back((adj, distance + 1));
                }
            }
        }

        distance_map
    }

    fn get_key(&self, positions: &[Index2D]) -> u32 {
        let cells = self.height * self.width;
        positions.iter().fold(0, |key, pos| key * cells + self.width * pos.0 + pos.1) as u32
    }
}

fn parse(lines: &[&[String]]) -> Vec<Bounded<char>> {
    lines.iter().map(|lines| Bounded::from(*lines)).collect_vec()
}
