use std::fmt::{Debug, Formatter};

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Number {
    None,
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Clubs,    // Krize
    Spades,   // Piky
    Hearts,   // Srdce
    Diamonds, // Kary
    Joker,    // Zolik
}

impl Debug for Number {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let representation = match self {
            Number::None => "",
            Number::Ace => "Ace",
            Number::Two => "2",
            Number::Three => "3",
            Number::Four => "4",
            Number::Five => "5",
            Number::Six => "6",
            Number::Seven => "7",
            Number::Eight => "8",
            Number::Nine => "9",
            Number::Ten => "10",
            Number::Jack => "Jack",
            Number::Queen => "Queen",
            Number::King => "King",
        };
        write!(f, "{}", representation)
    }
}

impl Debug for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let representation = match self {
            Type::Clubs => "Clubs",
            Type::Spades => "Spades",
            Type::Hearts => "Hearts",
            Type::Diamonds => "Diamonds",
            Type::Joker => "Joker",
        };
        write!(f, "{}", representation)
    }
}
