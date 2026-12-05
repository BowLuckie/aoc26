use aoc::get_input_file;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let nums = get_input_file("d01")
        .split("\n")
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?;

    let mut counts = [0u8; 1000];

    for n in nums {
        counts[n as usize] += 1;
    }

    let mut counts = counts.iter().enumerate().collect::<Vec<(usize, &u8)>>();
    counts.sort_unstable_by(|l, r| r.1.cmp(l.1));
    let counts = counts
        .iter()
        .filter(|c| c.1 != &0)
        .collect::<Vec<&(usize, &u8)>>();

    let high = counts[0].0 * counts[1].0 * counts[2].0;

    let low_vec3 = counts.last_chunk::<3>().unwrap();
    let low = low_vec3[0].0 * low_vec3[1].0 * low_vec3[2].0;
    println!(
        "high: {high}\n\
        low: {low}"
    );

    Ok(())
}
