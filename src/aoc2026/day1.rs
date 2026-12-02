fn parse(data: &str) -> Vec<i32> {
    data.lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

fn solve(ids: &[i32]) -> (i32, i32) {
    let mut freq = [[0; 2]; 1000];
    freq.iter_mut()
        .enumerate()
        .for_each(|(i, e)| e[0] = i as i32);
    for &id in ids {
        freq[id as usize][1] += 1;
    }

    freq.sort_unstable_by_key(|e| e[1]);

    let n = freq.len();
    let p1 = freq[n - 3..].iter().map(|e| e[0]).product();

    let i = freq.partition_point(|e| e[1] == 0);
    let p2 = freq[i..i + 3].iter().map(|e| e[0]).product();
    (p1, p2)
}

pub fn main() {
    let data = std::fs::read_to_string("data/2026/day1").unwrap();
    let ids = parse(&data);
    let (p1, p2) = solve(&ids);
    println!("part1: {p1}");
    println!("part2: {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let data = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let ids = parse(data.trim());
        assert_eq!((186276, 193050), solve(&ids));
    }
}
