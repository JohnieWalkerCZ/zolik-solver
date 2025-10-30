use super::card::Card;
use super::game::Game;
use std::io::{self, Write};

pub struct Controller {}

impl Controller {
    pub fn start_game() -> Game {
        let game = Game::new();

        return game;
    }

    pub fn query_table_cards(game: &mut Game) {
        print!("Put cards on the table: ");
        io::stdout().flush().unwrap();
        let cards = Controller::query_cards(None);
        game.add_cards_to_table(cards.clone());
    }

    pub fn query_player_cards(game: &mut Game) {
        print!("Enter your cards: ");
        io::stdout().flush().unwrap();
        let cards = Controller::query_cards(None);
        game.set_player_hand(cards.clone());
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
