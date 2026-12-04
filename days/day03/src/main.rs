use std::{eprintln, thread, vec};

use aoc::{Grid, xy_coor::XYCoor, xy_navigator::XYNavigator};

aoc::main!(part1, part2);

fn get_points_from_pair(a: &XYCoor, b: &XYCoor) -> Vec<XYCoor> {
    let top_right = XYCoor { x: a.x, y: b.y };
    let bottom_left = XYCoor { x: b.x, y: a.y };

    vec![a.clone(), top_right, bottom_left, b.clone()]
}

fn is_hash(c: &u8) -> bool {
    c == &b'#'
}

/// Counts the squares whose top-left corner is `top_left`.
fn squares_from(grid: &Grid<u8>, top_left: &XYCoor) -> i64 {
    if !grid.get(top_left).is_some_and(is_hash) {
        return 0;
    }
    let mut square_acount = 0i64;
    let mut candidate = XYCoor {
        x: top_left.x + 1,
        y: top_left.y + 1,
    };
    while grid.contains(&candidate) {
        if grid.get(&candidate).is_some_and(is_hash) {
            let is_square = get_points_from_pair(top_left, &candidate)
                .into_iter()
                .all(|point| grid.get(&point).is_some_and(is_hash));
            if is_square {
                square_acount += 1;
            }
        }
        candidate = XYCoor {
            x: candidate.x + 1,
            y: candidate.y + 1,
        };
    }
    square_acount
}

fn part1(input: &str) -> i64 {
    let grid = Grid::parse(input);
    let top_left_corners: Vec<XYCoor> = XYNavigator::new(&grid).collect();

    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    let chunk_size = top_left_corners.len().div_ceil(threads).max(1);
    eprintln!(
        "running on {} threads with {} chunks per thread",
        threads, chunk_size
    );

    thread::scope(|s| {
        let grid = &grid;
        // Spawn every thread first (collect), then join, so they run at the same time
        let handles: Vec<_> = top_left_corners
            .chunks(chunk_size)
            .map(|chunk| {
                s.spawn(move || {
                    chunk
                        .iter()
                        .map(|corner| squares_from(grid, corner))
                        .sum::<i64>()
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn part2(input: &str) -> i64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#...#
.....
.....
.....
#...#
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 1);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
