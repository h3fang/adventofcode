const fn build_octal_table<const N: usize>() -> [u32; N] {
    let mut table = [0; N];
    let mut n = 1;

    while n < N {
        table[n] = table[n >> 3] * 10 + (n & 7) as u32;
        n += 1;
    }

    table
}

static OCTAL_TABLE: [u32; 10_000] = build_octal_table();

fn parse(data: &str) -> Vec<Button> {
    data.trim()
        .split_ascii_whitespace()
        .map(|part| part.parse().unwrap())
        .collect()
}

#[derive(Debug)]
enum Button {
    Num(u32),
    Mul(u32),
    Div(u32),
    Replace((u32, u32)),
    Octal,
    Backspace,
}

impl std::str::FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(s) = s.strip_prefix("[").and_then(|s| s.strip_suffix("]")) {
            let button = match s {
                "oct" => Button::Octal,
                "bksp" => Button::Backspace,
                x if x.starts_with("*") => {
                    if let Ok(num) = x[1..].parse::<u32>() {
                        Button::Mul(num)
                    } else {
                        return Err(format!("invalid button {s}"));
                    }
                }
                x if x.starts_with("/") => {
                    if let Ok(num) = x[1..].parse::<u32>() {
                        Button::Div(num)
                    } else {
                        return Err(format!("invalid button {s}"));
                    }
                }
                x => {
                    if let Some(i) = x.find("->")
                        && let Ok(a) = x[..i].parse::<u32>()
                        && let Ok(b) = x[i + 2..].parse::<u32>()
                    {
                        Button::Replace((a, b))
                    } else if let Ok(num) = x.parse::<u32>() {
                        Button::Num(num)
                    } else {
                        return Err(format!("invalid button {s}"));
                    }
                }
            };
            return Ok(button);
        }
        Err(format!("invalid button {s}"))
    }
}

impl Button {
    fn press(&self, num: u32) -> u32 {
        match self {
            Button::Num(x) => num * 10 + x,
            Button::Mul(x) => num * x,
            Button::Div(x) => num / x,
            Button::Replace((a, b)) => {
                let mut digits = Vec::with_capacity(32);
                let mut x = num;
                if x == 0 {
                    digits.push(0);
                }
                while x > 0 {
                    digits.push(x % 10);
                    x /= 10;
                }
                digits.iter_mut().for_each(|d| {
                    if *d == *a {
                        *d = *b;
                    }
                });
                for d in digits.iter().rev() {
                    x = x * 10 + d;
                }
                x
            }
            Button::Octal => OCTAL_TABLE[num as usize],
            Button::Backspace => num / 10,
        }
    }
}

fn dfs(buttons: &[Button], presses: usize, num: u32, ans: &mut [bool]) {
    ans[num as usize] = true;

    if presses == 0 {
        return;
    }

    for b in buttons {
        let num1 = b.press(num);
        dfs(buttons, presses - 1, num1, ans);
    }
}

fn part1(buttons: &[Button]) -> u32 {
    let mut nums = vec![false; 1000];
    dfs(buttons, 3, 0, &mut nums);
    nums.into_iter()
        .enumerate()
        .filter(|(_, x)| *x)
        .map(|(i, _)| i as u32)
        .sum()
}

fn dfs2(buttons: &[Button], num: u32, ans: &mut [bool]) {
    for b in buttons {
        let num1 = b.press(num);
        if num1 >= 10000 || ans[num1 as usize] {
            continue;
        }
        ans[num1 as usize] = true;
        dfs2(buttons, num1, ans);
    }
}

fn part2(buttons: &[Button]) -> u32 {
    let mut nums = vec![false; 10000];
    nums[0] = true;
    dfs2(buttons, 0, &mut nums);
    nums.into_iter()
        .enumerate()
        .filter(|(_, x)| *x)
        .map(|(i, _)| i as u32)
        .sum()
}

pub fn main() {
    let data = std::fs::read_to_string("data/2026/day5").unwrap();
    let buttons = parse(&data);
    println!("part1: {}", part1(&buttons));
    println!("part2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let data = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse(data);
        assert_eq!(4268, part1(&buttons));
        assert_eq!(35332647, part2(&buttons));
    }

    #[test]
    fn button_press() {
        let b = Button::Num(9);
        assert_eq!(9, b.press(0));
        assert_eq!(99, b.press(9));

        let b = Button::Mul(3);
        assert_eq!(0, b.press(0));
        assert_eq!(6, b.press(2));

        let b = Button::Div(3);
        assert_eq!(0, b.press(0));
        assert_eq!(1, b.press(3));
        assert_eq!(1, b.press(4));

        let b = Button::Replace((0, 4));
        assert_eq!(4, b.press(0));
        assert_eq!(12, b.press(12));
        assert_eq!(14, b.press(10));

        let b = Button::Octal;
        assert_eq!(0, b.press(0));
        assert_eq!(173, b.press(123));
        assert_eq!(255, b.press(173));
        assert_eq!(23417, b.press(9999));

        let b = Button::Backspace;
        assert_eq!(12, b.press(123));
        assert_eq!(1, b.press(12));
        assert_eq!(0, b.press(1));
    }
}
