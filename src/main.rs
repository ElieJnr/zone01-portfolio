use input::processinput::process_input;
use solution::*;
use utils::{model::Player, utils::place_here};

fn main() {
    let mut me = Player::new();

    loop {
        if process_input(&mut me) {
            let coordinate_to_place = place_here(&me);
            println!("{} {}", coordinate_to_place.0, coordinate_to_place.1);
        };
    }
}
