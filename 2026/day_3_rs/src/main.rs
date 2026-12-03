use std::fs;

fn main() {
    let map: Vec<Vec<char>> = fs::read_to_string("input.txt")
        .unwrap()
        .trim_ascii()
        .split("\n")
        .map(|l| l.chars().collect())
        .collect();

    let rows = map.len();
    let cols = map[0].len();

    let mut count = 0;

    for x in 0..(rows - 1) {
        for y in 0..(cols - 1) {
            if map[x][y] != '#' {
                continue;
            }

            for z in 1..(rows - x).min(cols - y) {
                if map[x + z][y + z] == '#' && map[x + z][y] == '#' && map[x][y + z] == '#' {
                    println!("{} {} {}", x, y, z);
                    count += 1
                }
            }
        }
    }

    println!("{}", count);
}
