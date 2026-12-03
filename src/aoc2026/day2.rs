fn parse(data: &str) -> &[u8] {
    data.trim().as_bytes()
}

const PERIOD: i32 = 6;

fn color_index(color: u8) -> i32 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn part1(program: &[u8]) -> i32 {
    let mut curr = 0;

    for &color in program {
        let a = curr % PERIOD;
        let b = color_index(color);
        let d = b - a + if b <= a { PERIOD } else { 0 };
        curr += d;
    }

    curr
}

fn part2(program: &[u8]) -> i32 {
    let mut curr = 0;
    let mut freq = [0; PERIOD as usize];

    for &color in program {
        let b = color_index(color);
        freq[b as usize] += 1;
    }

    for b in [0, 5, 4, 3, 2, 1] {
        if freq[b as usize] == 0 {
            continue;
        }
        let a = curr % PERIOD;
        curr += b - a + if b <= a { PERIOD } else { 0 };
        curr += (freq[b as usize] - 1) * 6;
    }

    curr
}

pub fn main() {
    let data = std::fs::read_to_string("data/2026/day2").unwrap();
    let program = parse(&data);
    println!("part1: {}", part1(program));
    println!("part2: {}", part2(program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(16, part1(parse("obbvb")));
        assert_eq!(11, part1(parse("roygbv")));
        assert_eq!(30, part1(parse("vbgyor")));
        assert_eq!(35, part1(parse("vvvvvv")));
    }

    #[test]
    fn case2() {
        assert_eq!(32, part2(parse("rybryb")));
        assert_eq!(33, part2(parse("vrvbvg")));
        assert_eq!(55, part2(parse("groovyyoyo")));
        assert_eq!(103, part2(parse("roygbvroygbvroygbv")));
    }
}
