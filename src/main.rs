use std::cmp::Ordering;

struct Key {
    id: u32,
    metdata: Option<String>,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        match self.id.eq(&other.id) {
            true => true,
            false => false
        }
    }
}

#[derive(Eq, PartialEq)]
struct Citation {
    author: String,
    year: u32,
}

impl PartialOrd for Citation {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.author.partial_cmp(&other.author) {
            Some(Ordering::Equal) => self.year.partial_cmp(&other.year),
            author_ord => author_ord
        }
    }
}

fn main() {
    println!("HELLO WORLD AND HELLO THE END");
}