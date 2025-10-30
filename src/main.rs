mod libs;
use crate::libs::controller::Controller;

fn main() {
    let mut game = Controller::start_game();

    Controller::query_player_cards(&mut game);
    while !game.is_over() {
        Controller::query_table_cards(&mut game);
        game.play_round();
        game.display_status();
    }
}
