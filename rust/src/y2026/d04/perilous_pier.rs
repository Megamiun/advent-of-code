use itertools::Itertools;

#[allow(dead_code)]
pub fn get_sum_of_costs(lines: &[String]) -> usize {
    get_min_cost_fast(lines)
}

#[allow(dead_code)]
pub fn get_sum_of_complete_costs(lines: &[String]) -> usize {
    get_min_cost_fast(&[lines.iter().join("")])
}

fn get_min_cost(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().collect_vec())
        .map(|line|
            (1..line.len()).filter(|cost|
                (0..line.len())
                    .into_group_map_by(|index| index % cost).iter()
                    .map(|(_, chunk_ids)| chunk_ids.iter().map(|i| line[*i]))
                    .all(|chars| chars.filter(|&i| i != '?').all_equal())
            ).nth(0).unwrap_or(line.len())
        ).sum()
}

fn get_min_cost_fast(lines: &[String]) -> usize {
    lines.iter().map(|line| line.chars().collect_vec()).map(|line|
        (1..line.len()).filter(|&cost| {
            for start in 0..cost {
                let mut letter = None;
                for position in (start..line.len()).step_by(cost) {
                    let char = line[position];
                    if char != '?' && letter.is_some_and(|letter| letter != char) {
                        return false
                    }

                    if char != '?' {
                        letter = Some(char)
                    }
                }
            }

            true
        }).nth(0).unwrap_or(line.len())
    ).sum()
}

