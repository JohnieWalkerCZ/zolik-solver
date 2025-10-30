mod libs;
use crate::libs::controller::Controller;

fn main() {
    let mut game = Controller::start_game();

    while !game.is_over() {
        game.play_round();
    }
}
