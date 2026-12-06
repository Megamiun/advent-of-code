use itertools::Itertools;
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use std::collections::{HashMap, HashSet, VecDeque};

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

#[allow(dead_code)]
pub fn pt2(lines: &[String]) -> usize {
    0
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
