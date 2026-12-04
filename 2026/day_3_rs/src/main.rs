use std::fs;

fn main() {
    let map: Vec<Vec<char>> = fs::read_to_string("input.txt")
        .unwrap()
        .trim_ascii()
        .split("\n")
        .map(|l| l.chars().collect())
        .collect();

    let size = map.len();

    let mut count_p_1 = 0;
    let mut count_p_2 = 0;

    for x in 0..size {
        for y in 0..size {
            for n in 2..=(size - x).min(size - y) {
                let end = n - 1;

                for i in 0..end {
                    match (
                        map[x][y + i],
                        map[x + i][y + end],
                        map[x + end - i][y],
                        map[x + end][y + end - i],
                    ) {
                        ('#', '#', '#', '#') => {
                            if i == 0 {
                                count_p_1 += 1
                            }

                            count_p_2 += 1
                        }
                        _ => (),
                    }
                }
            }
        }
    }

    println!("{} {}", count_p_1, count_p_2);
}
