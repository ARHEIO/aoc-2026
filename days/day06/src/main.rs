use core::panic;
use std::{collections::{HashMap, HashSet}, eprintln, ops::Div, unreachable};

use aoc::{Grid, xy_coor::XYCoor};
use itertools::Itertools;

aoc::main!(part1, part2);

fn split_line(line: &str) -> (i64, Vec<i64>) {
    let stuff: Vec<&str> = line.split("-").collect();
    let a: i64 = stuff.get(0).unwrap().parse::<i64>().unwrap();
    let b: Vec<i64> = stuff.get(1).unwrap().split(",").map(|x| x.parse::<i64>().unwrap()).collect();
    (a, b)
}

type TheMap = HashMap<i64, HashSet<i64>>;

fn find_corner(map: &TheMap) -> i64 {
    for (number, neighbours) in map {
        if neighbours.len() == 2 {
            return *number;
        }
    }
    
    panic!("Could not find corner")
}

fn find_side_path(map: &TheMap) -> Vec<i64> {
    let corner = find_corner(map);
    let mut path: Vec<i64> = vec![corner];

    let mut recursion_limit = 0;
    'outer: loop {
        recursion_limit += 1;
        if recursion_limit > 10000 {
            panic!("TOO LONG")
        }

        let tail = path.last().unwrap();
        // nodes next to the most recent
        for friend in map.get(tail).unwrap() {
            // ensure we don't go backwards
            if !path.contains(friend) {
                let next_neighbours = map.get(friend).unwrap();
                if next_neighbours.len() == 2 {
                    path.push(*friend);
                    // eprintln!("path of side: {:?}", path);
                    break 'outer;
                } else if next_neighbours.len() == 3 {
                    path.push(*friend);
                    continue 'outer;
                }
            }
        }
    }
    
    path
}

fn find_centre(map: &TheMap) -> i64 {
    let side_path = find_side_path(map);
    let middle_index = side_path.len().div(2);

    let mut before_middle: Vec<&i64> = vec![side_path.get(middle_index - 1).unwrap()];
    let mut middle: Vec<&i64> = vec![side_path.get(middle_index).unwrap()];
    let mut after_middle: Vec<&i64> = vec![side_path.get(middle_index + 1).unwrap()];

    let get = |num: Option<&&i64>| -> &HashSet<i64> {
        map.get(num.unwrap()).unwrap()
    };

    for index in 0..middle_index+1 {
        eprintln!("current index {}", index);
        eprintln!("{:?}, {:?}, {:?}", before_middle, middle, after_middle);
        if index == middle_index {
            eprintln!("middle {}", (*middle.last().unwrap()).clone());
            return (*middle.last().unwrap()).clone();
        }

        for candidate in get(middle.last()) {
            if middle.contains(&candidate) || before_middle.contains(&candidate) || after_middle.contains(&candidate) {
                continue;
            }
            middle.push(candidate);
        }

        for new_before in get(before_middle.last()) {
            if !middle.contains(&new_before) && map.get(new_before).unwrap().contains(&middle.last().unwrap()) {
                before_middle.push(new_before);
            }
        }

        for new_after in get(after_middle.last()) {
            if !middle.contains(&new_after) && map.get(new_after).unwrap().contains(&middle.last().unwrap()) {
                after_middle.push(new_after);
            }
        }
    }
    0
}

fn make_map(input: Vec<&str>) -> TheMap {
    let mut map: TheMap = HashMap::new();

    let mut append = |k: i64, v: i64| {
        if let Some(conns) = map.get_mut(&k) {
            conns.insert(v);
        } else {
            let mut new_set: HashSet<i64, _> = HashSet::new();
            new_set.insert(v);
            map.insert(k, new_set);
        }
    };

    for line in input {
        let (k, connections) = split_line(line);
        connections.iter().for_each(|v| {
            append(k, *v);
            append(*v, k);
        });
    }
    map
}

fn find_in(map: &TheMap, neighbour_of: (&i64, &i64), not_in: &Vec<&i64>) -> i64 {
    for candidate in map.get(neighbour_of.0).unwrap() {
        if not_in.contains(&candidate) {
            continue;
        }
        if map.get(neighbour_of.1).unwrap().contains(candidate) {
            return *candidate;
        }
    }
    
    panic!("could not find a friend")
}

fn part1(input: &str) -> i64 {
    let _ = input;
    let map = make_map(input.split("\n").filter(|l| l.ne(&"")).collect_vec());
    find_centre(&map)
}

fn part2(input: &str) -> i64 {
    let map = make_map(input.split("\n").filter(|l| l.ne(&"")).collect_vec());
    let side_path = find_side_path(&map);
    let mut grid: Grid<i64> = Grid::new(side_path.len(), side_path.len(), 0);
    for i in 0..side_path.len() {
        let coor = XYCoor::new(i as i64, 0);
        grid.set(&coor, *side_path.get(i).unwrap());
    }
    for y in 1..side_path.len() {
        for x in 0..side_path.len() {
            // we are trying to find what goes here
            let coor = XYCoor::new(x as i64, y as i64);

            // get the coordinate above and 
            let above = XYCoor::new(x as i64, (y as i64) - 1);
            // get its neighbours
            let friends = map.get(grid.get(&above).unwrap()).unwrap();
            
            let n_e = XYCoor::new((x as i64) + 1, (y as i64) - 1);
            let n_w = XYCoor::new((x as i64) - 1, (y as i64) - 1);
            let n_n = XYCoor::new((x as i64), (y as i64) - 2);
            // go through friends until you find one that isn't already on the grid
            for f in friends {
                if grid.get_and(&n_e, |v| v == f) || grid.get_and(&n_w, |v| v == f) || grid.get_and(&above, |v| v == f) || grid.get_and(&n_n, |v| v == f) {
                    continue;
                }
                eprintln!("{} ({},{}) is below {} ({},{})", f, coor.x, coor.y, grid.get(&above).unwrap(), above.x, above.y);
                grid.set(&coor, *f);
                break;
            }
        }
    }

    eprintln!("{}", grid.to_string());
    0
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, vec};

use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }

    #[test]
    fn test_split_line() {
        let input = "5-7,6,2";
        assert_eq!(split_line(input), (5, vec![7, 6, 2]));
    }

    #[test]
    fn test_find_corner() {
        let map = make_map(EXAMPLE.split("\n").filter(|l| l.ne(&"")).collect_vec());
        assert_eq!(find_corner(&map), 4);
    }

    #[test]
    fn test_find_in() {
        let map = make_map(EXAMPLE.split("\n").filter(|l| l.ne(&"")).collect_vec());

        assert_eq!(find_in(&map, (&1, &9), &vec![&4]), 6);
    }

    #[test]
    fn test_find_length_of_side() {
        let map = make_map(EXAMPLE.split("\n").filter(|l| l.ne(&"")).collect_vec());
        let possibilities = vec![
            vec![4, 1, 3],
            vec![3, 8, 7],
            vec![7, 5, 2],
            vec![2, 9, 4],
            vec![4, 9, 2],
            vec![2, 5, 7],
            vec![7, 8, 3],
            vec![3, 1, 4],
        ];
        if possibilities.contains(&find_side_path(&map)) {
            assert_eq!(true, true);
        } else {
            assert_eq!(true, false);
        }
    }
}
