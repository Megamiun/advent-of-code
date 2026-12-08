use itertools::Itertools;

#[allow(dead_code)]
pub fn get_password(lines: &[String], delta: usize) -> String {
    let (seed, start, length) = parse_params(lines);

    discover_password(&seed.chars().collect_vec(), delta + start - 1, length, 1)
}

#[allow(dead_code)]
pub fn get_password_math(lines: &[String], delta: usize) -> String {
    let (seed, start, length) = parse_params(lines);

    let start = delta + start - 1;
    let end = start + length;

    let starts = get_range_ends(&seed, end);

    (start..end)
        .map(|position| discover_password_math(&seed, &starts, position))
        .join("").to_string()
}

fn discover_password(fragment: &Vec<char>, remaining: usize, length: usize, step: usize) -> String {
    if fragment.len() > remaining + length {
        return fragment[remaining..remaining + length].iter().join("");
    }

    let head = &fragment[..step];
    let tail = &fragment[1..];
    let next = tail.iter().chain(head.iter().rev()).copied().collect_vec();

    discover_password(&next, remaining - 1, length, step + 1)
}

fn discover_password_math(seed: &String, ends: &Vec<(usize, usize)>, position: usize) -> char {
    if position < seed.len() {
        return seed.chars().nth(position).unwrap();
    }

    let (group, last) = ends.iter()
        .filter(|(_, end)| *end >= position)
        .nth(0)
        .unwrap();

    discover_password_math(seed, ends, group + last - position)
}

fn get_range_ends(seed: &String, end: usize) -> Vec<(usize, usize)> {
    (1..).scan(seed.len() - 1, |acc, curr| {
        let prev = *acc;
        *acc = *acc + curr;
        Some((prev, *acc))
    }).take_while(|&(prev, _)| prev <= end)
        .map(|(_, curr)| curr)
        .enumerate()
        .collect_vec()
}

fn parse_params(lines: &[String]) -> (String, usize, usize) {
    (
        lines[0].splitn(2, ": ").nth(1).unwrap().to_string(),
        lines[1].splitn(2, ": ").nth(1).unwrap().parse().unwrap(),
        lines[2].splitn(2, ": ").nth(1).unwrap().parse().unwrap()
    )
}
