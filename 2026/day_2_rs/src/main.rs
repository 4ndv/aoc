use std::fs;

struct Position(pub isize);

#[derive(Copy, Clone)]
enum Checkpoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl From<char> for Checkpoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            _ => unreachable!("Why"),
        }
    }
}

impl From<isize> for Checkpoint {
    fn from(value: isize) -> Self {
        match value {
            0 => Self::R,
            1 => Self::O,
            2 => Self::Y,
            3 => Self::G,
            4 => Self::B,
            5 => Self::V,
            _ => unreachable!("How"),
        }
    }
}

impl Checkpoint {
    fn distance_to(&self, c: &Checkpoint) -> isize {
        let from = *self as isize;
        let to = *c as isize;

        if to > from {
            to - from
        } else {
            6 - (from - to)
        }
    }
}

impl Position {
    fn standing_at(&self) -> Checkpoint {
        Checkpoint::from(self.0 % 6)
    }

    fn move_to(&mut self, m: &Checkpoint) {
        self.0 += self.standing_at().distance_to(m)
    }
}

fn main() {
    let mut moves: Vec<Checkpoint> = fs::read_to_string("input.txt")
        .unwrap()
        .trim_ascii()
        .chars()
        .map(From::from)
        .collect();

    let mut pos_p_1 = Position { 0: 0 };
    let mut pos_p_2 = Position { 0: 0 };

    moves.iter().for_each(|x| pos_p_1.move_to(x));

    while moves.len() > 0 {
        let mut max: isize = 0;
        let mut max_at: usize = 0;

        for (i, c) in moves.iter().enumerate() {
            let dist = pos_p_2.standing_at().distance_to(c);

            if dist > max {
                max = dist;
                max_at = i;
            }

            if dist == 6 {
                break;
            }
        }

        let c = moves.remove(max_at);
        pos_p_2.move_to(&c);
    }

    println!("{}", pos_p_1.0);
    println!("{}", pos_p_2.0);
}
