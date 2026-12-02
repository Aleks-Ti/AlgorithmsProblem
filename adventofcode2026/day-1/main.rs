use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let identifiers: Vec<i32> = input.lines().map(|line| line.trim().parse::<i32>().unwrap()).collect();
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for &id in &identifiers {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut entries: Vec<(i32, usize)> = counts.into_iter().collect();

    entries.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut sum: i32 = 0;
    for (id, _) in entries.iter().take(3) {
        if sum == 0 { sum += id } else { sum *= id }
    }
    println!("{sum:?}");
}
