use super::model::Player;

pub fn return_player(s: &str) -> String {
    if s.contains("solution/target/debug/solution") && s.contains("p2") {
        "p2".to_string()
    } else {
        "p1".to_string()
    }
}

pub fn get_size(s: &str) -> Option<(i32, i32)> {
    let parts: Vec<&str> = s.trim_end_matches(':').split_whitespace().collect();
    let width = parts[1].parse::<i32>().ok()?;
    let height = parts[2].parse::<i32>().ok()?;
    Some((width, height))
}
pub fn format_map(map: Vec<String>) -> Vec<Vec<String>> {
    map.iter()
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .flat_map(|s| {
                    s.split("")
                        .skip(1)
                        .take(s.len())
                        .map(String::from)
                        .collect::<Vec<String>>()
                })
                .collect()
        })
        .collect()
}

pub fn vec_to_matrix(v: Vec<String>) -> Vec<Vec<String>> {
    let mut matrix: Vec<Vec<String>> = vec![];
    for line in v {
        matrix.push(
            line.split("")
                .skip(1)
                .take(line.len())
                .map(String::from)
                .collect(),
        );
    }
    matrix
}

pub fn can_place(me: &Player, coordinates: (i32, i32)) -> bool {
    let player = player(me);
    let opponent = opponent(me);
    let mut count = 0;
    for row in 0..me.piece_size.0 {
        for cols in 0..me.piece_size.1 {
            if coordinates.0 + row < me.anfield_size.0
                && coordinates.1 + cols < me.anfield_size.1
                && coordinates.1 + cols >= 0
                && coordinates.0 + row >= 0
            {
                if me.anfield[(coordinates.1 + cols) as usize][(coordinates.0 + row) as usize]
                    == opponent.0
                    || me.anfield[(coordinates.1 + cols) as usize][(coordinates.0 + row) as usize]
                        == opponent.1
                {
                    return false;
                }
                if me.piece[cols as usize][row as usize] == "O"
                    && (me.anfield[(coordinates.1 + cols) as usize][(coordinates.0 + row) as usize]
                        == player.0
                        || me.anfield[(coordinates.1 + cols) as usize]
                            [(coordinates.0 + row) as usize]
                            == player.1)
                {
                    count += 1;
                }
            } else {
                return false;
            }
        }
    }

    count == 1
}

pub fn place_here(me: &Player) -> (i32, i32) {
    let opponent = opponent(me);
    let center = (me.anfield_size.1 / 2, me.anfield_size.0 / 2);

    let mut opponent_position = (0, 0);
    for row in 0..me.anfield_size.1 {
        for col in 0..me.anfield_size.0 {
            if me.anfield[row as usize][col as usize] == opponent.0
                || me.anfield[row as usize][col as usize] == opponent.1
            {
                opponent_position = (col, row);
                break;
            }
        }
    }

    let mut best_position = (0, 0);
    let mut min_combined_distance = i32::MAX;

    for row in 0..me.anfield_size.1 {
        for col in 0..me.anfield_size.0 {
            let current_position = (col, row);

            if can_place(me, current_position) {
                let distance_to_center = (center.0 - row).abs() + (center.1 - col).abs();
                let distance_to_opponent =
                    (opponent_position.0 - col).abs() + (opponent_position.1 - row).abs();

                let combined_distance = distance_to_opponent * 2 + distance_to_center;

                if combined_distance < min_combined_distance {
                    min_combined_distance = combined_distance;
                    best_position = current_position;
                }
            }
        }
    }

    best_position
}

pub fn player(me: &Player) -> (String, String) {
    match me.player.as_str() {
        "p1" => (String::from("@"), String::from("a")),
        _ => (String::from("$"), String::from("s")),
    }
}

pub fn opponent(me: &Player) -> (String, String) {
    match me.player.as_str() {
        "p1" => (String::from("$"), String::from("s")),
        _ => (String::from("@"), String::from("a")),
    }
}
