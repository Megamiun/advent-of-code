use crate::util::bounded::Bounded;
use crate::util::collections::key_indexed::key_priority_queue::KeyPriorityQueue;
use crate::util::coordinates::Index2D;
use itertools::Itertools;
use rustc_hash::FxHashSet;

#[allow(dead_code)]
pub fn get_minimum_moves(lines: &[&[String]]) -> usize {
    parse(lines).iter().fold(1, |acc, map| acc * get_minimum_steps(map))
}

fn get_minimum_steps(map: &Bounded<char>) -> usize {
    map.get_all_coordinates_with_content_iter()
        .filter(|&(_, c)| *c == '@')
        .fold(0, |acc, (robot, _)| acc + map.get_min_path_for_exit(robot))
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
}


fn parse(lines: &[&[String]]) -> Vec<Bounded<char>> {
    lines.iter().map(|lines| Bounded::from(*lines)).collect_vec()
}
