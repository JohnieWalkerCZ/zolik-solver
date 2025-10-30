use std::io::{self, Write};

pub fn ask_confirm(question: &str) -> bool {
    loop {
        print!("{} ", question);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim() {
            "y" | "Y" => return true,
            "n" | "N" => return false,
            _ => println!("Please enter 'y' or 'n'"),
        }
    }
}

