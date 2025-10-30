use crate::libs::types::Number;
use crate::libs::types::Type;
use std::fmt::{Debug, Formatter};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Card {
    pub number: Number,
    pub card_type: Type,
}

impl Card {
    pub fn is_joker(&self) -> bool {
        self.card_type == Type::Joker
    }
    pub fn from_string(card_str: &str) -> Option<Card> {
        let len = card_str.len();
        if len == 1 && card_str.to_uppercase() == "J" {
            return Some(Card {
                number: Number::None,
                card_type: Type::Joker,
            });
        }

        if len < 2 || len > 3 {
            return None;
        }

        let (number_str, type_str) = if len == 2 {
            (&card_str[0..1], &card_str[1..2])
        } else {
            (&card_str[0..2], &card_str[2..3])
        };

        let number = match number_str.to_uppercase().as_str() {
            "A" => Number::Ace,
            "2" => Number::Two,
            "3" => Number::Three,
            "4" => Number::Four,
            "5" => Number::Five,
            "6" => Number::Six,
            "7" => Number::Seven,
            "8" => Number::Eight,
            "9" => Number::Nine,
            "10" => Number::Ten,
            "J" => Number::Jack,
            "Q" => Number::Queen,
            "K" => Number::King,
            _ => return None,
        };

        let card_type = match type_str.to_uppercase().as_str() {
            "C" => Type::Clubs,
            "S" => Type::Spades,
            "H" => Type::Hearts,
            "D" => Type::Diamonds,
            "Joker" => Type::Joker,
            _ => return None,
        };

        Some(Card { number, card_type })
    }
}

impl Debug for Card {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let number_str = match self.number {
            Number::None => "".to_string(),
            Number::Ace => "A".to_string(),
            Number::Two => "2".to_string(),
            Number::Three => "3".to_string(),
            Number::Four => "4".to_string(),
            Number::Five => "5".to_string(),
            Number::Six => "6".to_string(),
            Number::Seven => "7".to_string(),
            Number::Eight => "8".to_string(),
            Number::Nine => "9".to_string(),
            Number::Ten => "10".to_string(),
            Number::Jack => "J".to_string(),
            Number::Queen => "Q".to_string(),
            Number::King => "K".to_string(),
        };

        let type_str = match self.card_type {
            Type::Clubs => "C",
            Type::Spades => "S",
            Type::Hearts => "H",
            Type::Diamonds => "D",
            Type::Joker => "Joker",
        };

        write!(f, "{}{}", number_str, type_str)
    }
}
