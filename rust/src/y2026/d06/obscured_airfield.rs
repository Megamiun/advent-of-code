use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::IndexMut;
use crate::util::bounded::Bounded;
use crate::util::coordinates::{Diff, Index2D};
use crate::util::direction::Direction::{Down, Left, Right, Up};
use crate::util::parse_num::parse_usize;

#[allow(dead_code)]
pub fn get_center(lines: &[String]) -> usize {
    let graph = parse_graph(lines);

    let layer = graph.iter()
        .filter(|(_, values)| values.len() == 2)
        .map(|(k, _)| k)
        .copied()
        .collect_vec();

    get_center_node(&graph, &layer, &mut FxHashSet::from_iter(layer.iter().copied()))
}

#[allow(dead_code)]
pub fn get_light_coordinates_at(lines: &[String], id: usize, light_positions: &[Index2D]) -> String {
    let graph = &parse_graph(lines);

    let bounded = &mut Bounded::of_size(graph.len().isqrt(), graph.len().isqrt(), &Option::<usize>::None);

    let corner = graph.iter()
        .filter(|(_, values)| values.len() == 2)
        .nth(0).unwrap();

    bounded[&Index2D(0, 0)] = Some(*corner.0);

    for diag in 0..bounded.width * 2 {
        for x in 0..=diag {
            let pos = Index2D(x, diag - x);

            if !bounded.is_within(&pos) {
                continue;
            }

            let curr = bounded[&pos].unwrap();

            let get_neighbors = |bounded: &Bounded<Option<usize>>, pos| bounded.find_adjacent_with_content(pos)
                .filter_map(|(_, content)| *content)
                .collect_vec();

            let neighbors = get_neighbors(bounded, &pos);

            let non_visited = graph[&curr].iter()
                .filter(|node| !neighbors.contains(node))
                .copied()
                .collect_vec();

            let down_pos = &(pos + Down.get_dir()).unwrap();
            let down = if bounded.is_within(down_pos) {
                let neighbors = get_neighbors(bounded, down_pos);

                Some(
                    *bounded[down_pos].get_or_insert_with(|| *non_visited.iter()
                        .filter(|v| neighbors.iter().all(|n| graph[n].contains(*v)))
                        .nth(0).unwrap()))
            } else {
                None
            };

            let right_pos = &(pos + Right.get_dir()).unwrap();
            let right = if bounded.is_within(right_pos) {
                let neighbors = get_neighbors(bounded, right_pos);

                Some(
                    *bounded[right_pos].get_or_insert_with(|| *non_visited.iter()
                        .filter(|&v| down.is_none_or(|dv| dv != *v) && neighbors.iter().all(|n| graph[n].contains(v)))
                        .nth(0).unwrap()))
            } else {
                None
            };

            if down.is_some() && right.is_some() {
                let diagonal_pos = &(right_pos + Down.get_dir()).unwrap();

                let down_connections = &graph[&down.unwrap()];
                let right_connections = &graph[&right.unwrap()];

                bounded[diagonal_pos] =
                    down_connections.iter()
                        .filter(|&&value| curr != value)
                        .filter(|&value| right_connections.contains(value))
                        .copied().nth(0);
            };
        }
    }

    let nodes = (0..light_positions.len())
        .map(|index| (bounded.find_first(&Some(index + 1)).unwrap(), light_positions[index]))
        .collect_vec();

    let center = Index2D(bounded.width / 2, bounded.height / 2);

    for flipped in [true, false] {
        for turns in 0..4 {
            let flip = |&Index2D(x, y): &Index2D| -> Index2D {
                if !flipped {
                    return Index2D(x, y)
                }
                Index2D(bounded.width - x, y)
            };

            let rotate = |start: &Index2D| -> Index2D {
                (center + (0..turns).fold(start - center, |Diff(x, y), _| Diff(y, -x))).unwrap()
            };

            let correct = |start: &Index2D| -> Index2D {
                flip(&rotate(start))
            };

            let diffs = nodes.iter()
                .map(|(original, target)| target - correct(original))
                .collect_vec();

            if diffs.iter().all_equal() {
                let diff = diffs[0];
                let Index2D(x, y) = (correct(&bounded.find_first(&Some(id)).unwrap()) + diff).unwrap();
                return format!("{},{}", x, y)
            }
        }
    }

    "".to_string()
}

fn get_center_node(graph: &FxHashMap<usize, Vec<usize>>, layer: &Vec<usize>, visited: &mut FxHashSet<usize>) -> usize {
    let next_layer = layer.iter()
        .flat_map(|node| graph[node].iter())
        .filter(|&&next| visited.insert(next))
        .copied()
        .collect_vec();

    if next_layer.len() == 1 {
        return next_layer[0]
    }

    get_center_node(graph, &next_layer, visited)
}

fn parse_graph(lines: &[String]) -> FxHashMap<usize, Vec<usize>> {
    let mut graph = FxHashMap::<usize, Vec<usize>>::default();

    lines.iter().for_each(|line| {
        let values = line.split(|c| c < '0' ).map(parse_usize).collect_vec();

        let head = vec![values[0]];
        let tail = values.iter().dropping(1).copied().collect_vec();

        append(&mut graph, values[0], &tail);

        tail.iter().for_each(|&num| append(&mut graph, num, &head))
    });

    graph
}

fn append(data: &mut HashMap<usize, Vec<usize>, FxBuildHasher>, key: usize, content: &Vec<usize>) {
    data.entry(key)
        .or_insert(vec![])
        .extend(content)
}
