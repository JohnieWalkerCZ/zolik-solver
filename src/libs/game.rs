use crate::libs::card::Card;
use crate::libs::controller::Controller;
use crate::libs::helper::ask_confirm;
use crate::libs::solver::Solver;
use std::io::{self, Write};

pub struct Game {
    table_cards: Vec<Card>,
    hand: Vec<Card>,
}

impl Game {
    pub fn new() -> Game {
        Game {
            table_cards: Vec::new(),
            hand: Vec::new(),
        }
    }

    pub fn set_player_hand(&mut self, cards: Vec<Card>) {
        self.hand = cards;
    }

    pub fn add_cards_to_hand(&mut self, cards: Vec<Card>) {
        for card in cards {
            self.hand.push(card);
        }
    }

    pub fn remove_cards_from_hand(&mut self, cards: Vec<Card>) -> Vec<Card> {
        let mut removed_cards = Vec::new();
        for card in cards {
            if let Some(removed_card) = self.remove_from_hand(&card) {
                removed_cards.push(removed_card);
            }
        }
        removed_cards
    }

    fn remove_from_hand(&mut self, card: &Card) -> Option<Card> {
        if let Some(pos) = self.hand.iter().position(|x| x == card) {
            Some(self.hand.remove(pos))
        } else {
            None
        }
    }

    pub fn move_cards_to_table(&mut self, cards: Vec<Card>) {
        let removed_cards = self.remove_cards_from_hand(cards.clone());
        self.add_cards_to_table(removed_cards);
    }

    pub fn add_cards_to_table(&mut self, cards: Vec<Card>) {
        for card in cards {
            self.table_cards.push(card);
        }
    }

    pub fn is_over(&self) -> bool {
        if self.hand.is_empty() {
            true
        } else {
            false
        }
    }

    pub fn display_status(&self) {
        println!("-----------------------------------");
        println!("Current table cards: {:?}", self.table_cards);
        println!("Your current hand: {:?}", self.hand);
        println!("-----------------------------------");
    }

    pub fn play_round(&mut self) {
        let solution = Solver::find_best_move(&self.table_cards, &self.hand);
        let cards_to_play = solution.cards_to_play;
        if cards_to_play.is_empty() {
            println!("No valid moves available. You must take a card this round.");
            print!("Enter the card you took: ");
            io::stdout().flush().unwrap();
            let new_card = Controller::query_cards(Some(1));
            self.add_cards_to_hand(vec![new_card[0].clone()]);
        } else {
            println!("Cards to play this round: {:?}", cards_to_play);
            if ask_confirm("Do you want to play these cards? (y/n)") {
                println!("You played: {:?}", cards_to_play);
                println!("Groups: {:?}", solution.groups_formed);
                self.move_cards_to_table(cards_to_play);
            } else {
                if ask_confirm("Do you want to take a card instead? (y/n)") {
                    print!("Enter the card you took: ");
                    io::stdout().flush().unwrap();
                    let new_card = Controller::query_cards(Some(1));
                    self.add_cards_to_hand(vec![new_card[0].clone()]);
                } else {
                    println!("Custom cards played.");
                    let custom_cards = Controller::query_cards(None);
                    self.move_cards_to_table(custom_cards);
                }
            }
        }
    }
}
