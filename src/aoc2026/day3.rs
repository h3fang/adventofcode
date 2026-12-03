use rayon::prelude::*;

fn parse(data: &str) -> Vec<&[u8]> {
    data.trim().lines().map(|line| line.as_bytes()).collect()
}

fn part1(grid: &[&[u8]]) -> i32 {
    let (m, n) = (grid.len(), grid[0].len());
    let mut ans = 0;

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == b'.' {
                continue;
            }
            for d in 1.. {
                if i + d >= m || j + d >= n {
                    break;
                }
                if grid[i][j + d] == b'#' && grid[i + d][j] == b'#' && grid[i + d][j + d] == b'#' {
                    ans += 1;
                }
            }
        }
    }
    ans
}

fn count(points: &[(i32, i32)], grid: &[&[u8]]) -> i32 {
    let m = grid.len() as i32;
    let n = grid[0].len() as i32;

    points
        .par_iter()
        .enumerate()
        .map(|(i, &(r1, c1))| {
            let mut cnt = 0;
            for &(r2, c2) in &points[i + 1..] {
                // 中点 M = ((r1+r2)/2, (c1+c2)/2)
                // 半对角向量 v = ((r2-r1)/2, (c2-c1)/2)
                // 旋转 90° 后得到另外两个顶点
                let sr = r1 + r2;
                let sc = c1 + c2;
                let dr = r2 - r1;
                let dc = c2 - c1;

                // B = ((sr - dc)/2, (sc + dr)/2)
                // D = ((sr + dc)/2, (sc - dr)/2)
                let b0 = (sr - dc) >> 1;
                let b1 = (sc + dr) >> 1;
                let d0 = (sr + dc) >> 1;
                let d1 = (sc - dr) >> 1;

                if b0 < 0 || b0 >= m || b1 < 0 || b1 >= n {
                    continue;
                }
                if d0 < 0 || d0 >= m || d1 < 0 || d1 >= n {
                    continue;
                }

                if grid[b0 as usize][b1 as usize] == b'#' && grid[d0 as usize][d1 as usize] == b'#'
                {
                    cnt += 1;
                }
            }
            cnt
        })
        .sum()
}

fn part2(grid: &[&[u8]]) -> i32 {
    let m = grid.len();
    let n = grid[0].len();

    let mut odd = Vec::with_capacity(m * n / 2);
    let mut even = Vec::with_capacity(m * n / 2);
    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                if (i + j) & 1 == 0 {
                    even.push((i as i32, j as i32));
                } else {
                    odd.push((i as i32, j as i32));
                }
            }
        }
    }

    (count(&odd, grid) + count(&even, grid)) / 2
}

pub fn main() {
    let data = std::fs::read_to_string("data/2026/day3").unwrap();
    let grid = parse(&data);
    println!("part1: {}", part1(&grid));
    println!("part2: {}", part2(&grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let data = "
.##..
.##.#
.....
#.##.
..##.
";
        let grid = parse(data);
        assert_eq!(2, part1(&grid));
    }

    #[test]
    fn case2() {
        let data = "
#.#.#
.....
#.#.#
.....
#.#.#
";
        let grid = parse(data);
        assert_eq!(5, part1(&grid));
    }

    #[test]
    fn case3() {
        let data = "
#####
#####
#####
#####
#####
";
        let grid = parse(data);
        assert_eq!(30, part1(&grid));
    }

    #[test]
    fn case4() {
        let data = "
.#...
....#
.....
#....
...#.
";
        let grid = parse(data);
        assert_eq!(1, part2(&grid));
    }

    #[test]
    fn case5() {
        let data = "
#.###
.##.#
##.##
.#.#.
.##.#
";
        let grid = parse(data);
        assert_eq!(5, part2(&grid));
    }

    #[test]
    fn case6() {
        let data = "
#######
#######
#######
#######
#######
#######
#######
";
        let grid = parse(data);
        assert_eq!(196, part2(&grid));
    }
}
