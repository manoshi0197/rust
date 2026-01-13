use rand::seq::SliceRandom; // brings `shuffle()` method into scope from rand crate
use rand::thread_rng;       // brings `thread_rng()` function into scope

#[derive(Debug)] // derive Debug trait to print struct
struct Deck {
    cards: Vec<String>, // vector to store cards
}

impl Deck {
    fn new() -> Self {
        // List of suits
        let suits = ["Hearts", "Diamonds", "Clubs", "Spades"];

        // List of values
        let values = [
            "Ace", "2", "3", "4", "5", "6", "7",
            "8", "9", "10", "Jack", "Queen", "King",
        ];

        // Mutable vector because we will push cards into it
        let mut cards: Vec<String> = Vec::new();

        // Double nested for loop to create all combinations (52 cards)
        for suit in suits {
            for value in values {
                let card = format!("{} of {}", value, suit);
                cards.push(card);
            }
        }

        // Create the deck using the generated cards (implicit return)
        Deck { cards }
    }

    fn shuffle(&mut self) {
        // thread_rng function from rand crate
        let mut rng = thread_rng();

        // shuffle method from rand crate (requires SliceRandom trait)
        self.cards.shuffle(&mut rng);
    }

    fn deal(&mut self, num_cards: usize)
    
}

fn main() {
    // Create a new deck (associated function with struct definition)
    let mut deck = Deck::new();

    // Shuffle the deck
    deck.shuffle();

    // Print the deck using Debug trait
    println!("Here's your deck: {:#?}", deck);
}
