use std::io::{self, BufRead};

use crate::utils::{model::Player, utils::*};

pub fn process_input(me: &mut Player) -> bool {
    let mut check = false;
    me.piece.clear();
    me.anfield.clear();

    let stdin = io::stdin();
    let mut map: Vec<String> = vec![];
    let mut piece: Vec<String> = vec![];
    let mut in_map = false;
    let mut in_piece = false;
    let mut piece_size = 0;

    for line in stdin.lock().lines() {
        let line = line.expect("Failed to read line");
        if line.starts_with("$$$") {
            me.player = return_player(&line);
        } else if line.starts_with("Anfield") {
            me.anfield_size = get_size(&line).unwrap();
            in_map = true;
        } else if in_map && !line.starts_with("Piece") {
            map.push(line.clone());
        } else if line.starts_with("Piece") {
            me.piece_size = get_size(&line).unwrap();
            piece_size = me.piece_size.1;
            in_map = false;
            in_piece = true;
            me.piece.clear();
        } else if in_piece && piece_size != 0 {
            piece.push(line);
        } else {
            continue;
        }

        if in_piece && piece.len() == piece_size as usize {
            check = true;
            break;
        }
    }
    me.anfield = format_map(map.split_at(1).1.to_vec());
    me.piece = vec_to_matrix(piece);
    check
}
