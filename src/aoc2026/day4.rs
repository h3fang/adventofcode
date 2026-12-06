fn parse(data: &str) -> &str {
    data.trim()
}

fn dfs(i: usize, barcode: &[u8], instructions: &mut [u8]) -> bool {
    let len = instructions.len();
    if i == len {
        return barcode
            .iter()
            .enumerate()
            .all(|(i, &b)| b == b'?' || b == instructions[i % len]);
    }

    if instructions[i] != b'?' {
        dfs(i + 1, barcode, instructions)
    } else {
        for &b in b"roygbv" {
            instructions[i] = b;
            if dfs(i + 1, barcode, instructions) {
                return true;
            }
            instructions[i] = b'?';
        }
        false
    }
}

fn find_shortest_instructions(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    let mut mask = 0u32;
    for &b in barcode {
        if b != b'?' {
            mask |= 1 << (b - b'a');
        }
    }
    let unique = mask.count_ones() as usize;

    if unique == 0 {
        return 1;
    }

    let n = barcode.len();
    for i in unique..n {
        let mut instructions = barcode[..i].to_vec();
        let mut valid = true;
        for (j, &b) in barcode.iter().enumerate() {
            if b == b'?' {
                continue;
            }
            if instructions[j % i] != b'?' && instructions[j % i] != b {
                valid = false;
                break;
            }
            instructions[j % i] = b;
        }
        if valid && dfs(0, barcode, &mut instructions) {
            return i;
        }
    }
    n
}

fn part1(barcodes: &str) -> usize {
    barcodes.lines().map(find_shortest_instructions).sum()
}

fn part2(barcodes: &str) -> usize {
    let barcode: Vec<u8> = barcodes
        .as_bytes()
        .iter()
        .filter(|&b| !b.is_ascii_whitespace())
        .copied()
        .collect();
    let barcode = unsafe { std::str::from_utf8_unchecked(&barcode) };
    find_shortest_instructions(barcode)
}

pub fn main() {
    let data = std::fs::read_to_string("data/2026/day4").unwrap();
    let barcodes = parse(&data);
    println!("part1: {}", part1(barcodes));
    println!("part2: {}", part2(barcodes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let data = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        let barcodes = parse(data);
        assert_eq!(16, part1(barcodes));
    }

    #[test]
    fn case2() {
        let data = "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
        let barcodes = parse(data);
        assert_eq!(16, part2(barcodes));
    }
}
