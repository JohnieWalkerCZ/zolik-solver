use crate::libs::card::Card;
use crate::libs::types::Type;
use std::collections::HashSet;
use std::fmt::{Debug, Formatter};
use crate::libs::types::Number;

pub struct Solution {
    pub cards_to_play: Vec<Card>,
    pub groups_formed: Vec<Vec<Card>>,
}

impl Debug for Solution {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cards to play: {:?}\nGroups formed: {:?}", self.cards_to_play, self.groups_formed)
    }
}

pub struct Solver {}

impl Solver {
    pub fn find_best_move(table_cards: &Vec<Card>, player_hand: &Vec<Card>) -> Solution {
        
        let mut best_solution = Solution {
            cards_to_play: Vec::new(),
            groups_formed: Vec::new(),
        };
        
        // Try all possible subsets of hand cards, from largest to smallest
        for subset_size in (1..=player_hand.len()).rev() {
            let combinations = Self::generate_combinations(player_hand, subset_size);
            
            for combination in combinations {
                // Clone the combination for the first check
                let combination_clone = combination.clone();
                
                // Check if this combination + table cards forms a valid table
                let mut all_cards = table_cards.clone();
                all_cards.extend(combination_clone.clone());
                
                if let Some(groups) = Self::find_valid_partition(&all_cards) {
                    if combination_clone.len() > best_solution.cards_to_play.len() {
                        best_solution.cards_to_play = combination_clone;
                        best_solution.groups_formed = groups;
                        // If we found the maximum possible, return immediately
                        if best_solution.cards_to_play.len() == player_hand.len() {
                            return best_solution;
                        }
                    }
                }
                
                // Also check if the combination alone forms valid groups
                if let Some(groups) = Self::find_valid_partition(&combination) {
                    if combination.len() > best_solution.cards_to_play.len() {
                        best_solution.cards_to_play = combination;
                        best_solution.groups_formed = groups;
                        if best_solution.cards_to_play.len() == player_hand.len() {
                            return best_solution;
                        }
                    }
                }
            }
            
            // If we found a solution at this size, we can stop searching smaller sizes
            if !best_solution.cards_to_play.is_empty() {
                break;
            }
        }
        
        best_solution
    }
    
    fn find_valid_partition(cards: &Vec<Card>) -> Option<Vec<Vec<Card>>> {
        if cards.is_empty() {
            return Some(Vec::new());
        }
        
        let mut best_partition = Vec::new();
        let mut current_partition = Vec::new();
        let mut used = vec![false; cards.len()];
        
        if Self::partition_backtrack(cards, &mut used, &mut current_partition, &mut best_partition, 0) {
            Some(best_partition)
        } else {
            None
        }
    }
    
    fn partition_backtrack(
        cards: &Vec<Card>,
        used: &mut Vec<bool>,
        current_partition: &mut Vec<Vec<Card>>,
        best_partition: &mut Vec<Vec<Card>>,
        start_idx: usize,
    ) -> bool {
        // If all cards are used, we found a valid partition
        if used.iter().all(|&u| u) {
            *best_partition = current_partition.clone();
            return true;
        }
        
        // Find first unused card
        let mut idx = start_idx;
        while idx < cards.len() && used[idx] {
            idx += 1;
        }
        
        if idx >= cards.len() {
            return false;
        }
        
        // Try to form number groups of size 3 and 4
        for group_size in &[3, 4] {
            // Only try same number groups (no more same-type groups for non-straights)
            let number_groups = Self::find_valid_groups(cards, used, idx, |c1, c2| {
                c1.number == c2.number || c1.is_joker() || c2.is_joker()
            }, *group_size);
            
            for group in number_groups {
                // Check joker count
                let joker_count = group.iter().filter(|&&i| cards[i].is_joker()).count();
                if joker_count <= 2 {
                    let card_group: Vec<Card> = group.iter().map(|&i| cards[i].clone()).collect();
                    
                    // Validate this is a proper number group
                    if Self::is_valid_number_group(&card_group) {
                        current_partition.push(card_group);
                        for &card_idx in &group {
                            used[card_idx] = true;
                        }
                        
                        if Self::partition_backtrack(cards, used, current_partition, best_partition, idx + 1) {
                            return true;
                        }
                        
                        for &card_idx in &group {
                            used[card_idx] = false;
                        }
                        current_partition.pop();
                    }
                }
            }
        }
        
        // Try to form straights of any size >= 3 (still allowed)
        for straight_size in 3..=(cards.len() - used.iter().filter(|&&u| u).count()) {
            let straight_groups = Self::find_straight_groups(cards, used, idx, straight_size);
            
            for group in straight_groups {
                let card_group: Vec<Card> = group.iter().map(|&i| cards[i].clone()).collect();
                if Self::is_valid_straight(&card_group) {
                    current_partition.push(card_group);
                    for &card_idx in &group {
                        used[card_idx] = true;
                    }
                    
                    if Self::partition_backtrack(cards, used, current_partition, best_partition, idx + 1) {
                        return true;
                    }
                    
                    for &card_idx in &group {
                        used[card_idx] = false;
                    }
                    current_partition.pop();
                }
            }
        }
        
        false
    }
    
    fn is_valid_number_group(group: &Vec<Card>) -> bool {
        if group.len() < 3 || group.len() > 4 {
            return false;
        }
        
        let joker_count = group.iter().filter(|card| card.is_joker()).count();
        if joker_count > 2 {
            return false;
        }
        
        // Get all non-joker cards
        let non_jokers: Vec<&Card> = group.iter().filter(|card| !card.is_joker()).collect();
        
        if non_jokers.is_empty() {
            // Group with only jokers is invalid for number groups
            return false;
        }
        
        // All non-joker cards must have the same number
        let first_number = &non_jokers[0].number;
        if !non_jokers.iter().all(|card| &card.number == first_number) {
            return false;
        }
        
        // All non-joker cards must have distinct symbols
        let symbols: HashSet<&Type> = non_jokers.iter().map(|card| &card.card_type).collect();
        if symbols.len() != non_jokers.len() {
            return false;
        }
        
        true
    }
    
    // Helper methods remain the same...
    fn generate_combinations(hand: &Vec<Card>, size: usize) -> Vec<Vec<Card>> {
        let mut result = Vec::new();
        let mut current = Vec::new();
        Self::combine(hand, size, 0, &mut current, &mut result);
        result
    }
    
    fn combine(hand: &Vec<Card>, size: usize, start: usize, current: &mut Vec<Card>, result: &mut Vec<Vec<Card>>) {
        if current.len() == size {
            result.push(current.clone());
            return;
        }
        
        for i in start..hand.len() {
            current.push(hand[i].clone());
            Self::combine(hand, size, i + 1, current, result);
            current.pop();
        }
    }
    
    fn find_valid_groups<F>(
        cards: &Vec<Card>,
        used: &Vec<bool>,
        start_idx: usize,
        predicate: F,
        group_size: usize,
    ) -> Vec<Vec<usize>>
    where
        F: Fn(&Card, &Card) -> bool,
    {
        let mut groups = Vec::new();
        let mut current_group = vec![start_idx];
        let start_card = &cards[start_idx];
        
        Self::find_group_combinations(
            cards,
            used,
            &mut current_group,
            &mut groups,
            start_idx + 1,
            group_size,
            start_card,
            &predicate,
        );
        
        groups
    }
    
    fn find_group_combinations<F>(
        cards: &Vec<Card>,
        used: &Vec<bool>,
        current_group: &mut Vec<usize>,
        groups: &mut Vec<Vec<usize>>,
        start: usize,
        target_size: usize,
        base_card: &Card,
        predicate: &F,
    ) where
        F: Fn(&Card, &Card) -> bool,
    {
        if current_group.len() == target_size {
            groups.push(current_group.clone());
            return;
        }
        
        for i in start..cards.len() {
            if !used[i] && predicate(base_card, &cards[i]) {
                // Check that all cards in the group are distinct
                let all_distinct = current_group.iter().all(|&idx| {
                    cards[idx].number != cards[i].number || cards[idx].card_type != cards[i].card_type
                });
                
                if all_distinct {
                    current_group.push(i);
                    Self::find_group_combinations(
                        cards,
                        used,
                        current_group,
                        groups,
                        i + 1,
                        target_size,
                        base_card,
                        predicate,
                    );
                    current_group.pop();
                }
            }
        }
    }
    
    fn find_straight_groups(
        cards: &Vec<Card>,
        used: &Vec<bool>,
        start_idx: usize,
        group_size: usize,
    ) -> Vec<Vec<usize>> {
        let mut groups = Vec::new();
        let mut current_group = vec![start_idx];
        
        Self::find_straight_combinations(
            cards,
            used,
            &mut current_group,
            &mut groups,
            start_idx + 1,
            group_size,
        );
        
        groups
    }
    
    fn find_straight_combinations(
        cards: &Vec<Card>,
        used: &Vec<bool>,
        current_group: &mut Vec<usize>,
        groups: &mut Vec<Vec<usize>>,
        start: usize,
        target_size: usize,
    ) {
        if current_group.len() == target_size {
            groups.push(current_group.clone());
            return;
        }
        
        for i in start..cards.len() {
            if !used[i] {
                current_group.push(i);
                Self::find_straight_combinations(
                    cards,
                    used,
                    current_group,
                    groups,
                    i + 1,
                    target_size,
                );
                current_group.pop();
            }
        }
    }
    
    fn is_valid_straight(group: &Vec<Card>) -> bool {
        if group.len() < 3 {
            return false;
        }
        
        let joker_count = group.iter().filter(|card| card.is_joker()).count();
        
        // Check for adjacent jokers restriction
        let mut has_adjacent_jokers = false;
        for i in 0..group.len() - 1 {
            if group[i].is_joker() && group[i + 1].is_joker() {
                has_adjacent_jokers = true;
                break;
            }
        }
        if has_adjacent_jokers {
            return false;
        }
        
        // Get non-joker cards and determine suit
        let non_jokers: Vec<&Card> = group.iter().filter(|card| !card.is_joker()).collect();
        if non_jokers.is_empty() {
            return false; // Can't have a straight with only jokers
        }
        
        // All non-joker cards must have same suit
        let first_suit = &non_jokers[0].card_type;
        if !non_jokers.iter().all(|card| &card.card_type == first_suit) {
            return false;
        }
        
        // Convert to numerical values and sort
        let mut values: Vec<i32> = non_jokers
            .iter()
            .map(|card| Self::card_value(card))
            .collect();
        values.sort();

        // Check if we can form a straight with the given jokers
        Self::can_form_straight_with_jokers(&values, joker_count, group.len())
    }
    
    fn can_form_straight_with_jokers(
        values: &[i32],
        joker_count: usize,
        total_length: usize,
    ) -> bool {
        let needed_length = total_length;
        let available_non_jokers = values.len();
        
        if available_non_jokers + joker_count != needed_length {
            return false;
        }
        
        // Handle case where we have only 3 cards (simple straight)
        if needed_length == 3 {
            if available_non_jokers == 3 {
                // Check if the three cards form a straight
                return (values[0] + 1 == values[1] && values[1] + 1 == values[2]) ||
                       (values[0] == 1 && values[1] == 12 && values[2] == 13) || // A, Q, K
                       (values[0] == 1 && values[1] == 13 && values[2] == 12) || // A, K, Q  
                       (values[0] == 12 && values[1] == 13 && values[2] == 1) || // Q, K, A
                       (values[0] == 13 && values[1] == 1 && values[2] == 2) ||  // K, A, 2
                       (values[0] == 13 && values[1] == 12 && values[2] == 1);   // K, Q, A
            } else if available_non_jokers == 2 {
                // With one joker, check if the gap is 1 or we have wrap-around
                let gap = values[1] - values[0];
                return gap == 1 || gap == 2 || 
                       (values[0] == 1 && values[1] == 13) || // A and K
                       (values[0] == 1 && values[1] == 12) || // A and Q  
                       (values[0] == 12 && values[1] == 13);  // Q and K
            } else if available_non_jokers == 1 {
                // With two jokers, any single card can form a straight
                return true;
            }
        }
        
        // For longer straights, use the gap calculation method
        let mut gaps = 0;
        for i in 1..values.len() {
            let gap_size = values[i] - values[i - 1] - 1;
            if gap_size < 0 {
                return false; // Duplicate values
            }
            gaps += gap_size;
        }
        
        // Also consider the potential extension at both ends
        let min_value = values[0];
        let max_value = values[values.len() - 1];
        let span_needed = (needed_length - 1) as i32;
        let current_span = max_value - min_value;
        
        let missing_at_ends = span_needed - current_span - gaps;
        
        gaps + missing_at_ends.max(0) <= joker_count as i32
    }    
    fn card_value(card: &Card) -> i32 {
        match card.number {
            Number::Ace => 1,
            Number::Two => 2,
            Number::Three => 3,
            Number::Four => 4,
            Number::Five => 5,
            Number::Six => 6,
            Number::Seven => 7,
            Number::Eight => 8,
            Number::Nine => 9,
            Number::Ten => 10,
            Number::Jack => 11,
            Number::Queen => 12,
            Number::King => 13,
            Number::None => 0,
        }
    }
}
