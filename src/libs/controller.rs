use super::card::Card;
use super::game::Game;
use std::io::{self, Write};

pub struct Controller {}

impl Controller {
    pub fn start_game() -> Game {
        let mut game = Game::new();

        Controller::query_table_cards(&mut game);

        Controller::query_player_cards(&mut game);

        return game;
    }

    fn query_table_cards(game: &mut Game) {
        print!("Enter cards on the table (e.g., 'AS KH 10D'): ");
        io::stdout().flush().unwrap();
        let cards = Controller::query_cards(None);
        game.set_table_cards(cards.clone());
        println!("Table cards: {:?}", cards);
    }

    fn query_player_cards(game: &mut Game) {
        print!("Enter your cards (e.g., '2C 3D 4H'): ");
        io::stdout().flush().unwrap();
        let cards = Controller::query_cards(None);
        game.set_player_hand(cards.clone());
        println!("Your cards: {:?}", cards);
    }

    fn parse_cards(input: &str, limit: Option<i8>) -> Vec<Card> {
        let mut cards = Vec::new();
        for card_str in input
            .split_whitespace()
            .take(limit.unwrap_or(i8::MAX) as usize)
        {
            if let Some(card) = Card::from_string(card_str) {
                cards.push(card);
            } else {
                println!("Invalid card format: {}", card_str);
            }
        }
        cards
    }

    pub fn query_cards(limit: Option<i8>) -> Vec<Card> {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input = input.trim();
        let cards = Controller::parse_cards(input, limit);
        cards
    }
}
