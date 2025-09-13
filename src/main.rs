use std::{
    collections::{BTreeMap, HashSet},
    io, vec,
};

fn main() {
    let stdin = io::stdin();

    let mut words = vec![];

    for line in stdin.lines() {
        let line = line.unwrap();

        let word = line.trim().to_owned();

        let word = Word::new(word);

        words.push(word);
    }

    let mut green_map: BTreeMap<&Letter, Vec<&Word>> = BTreeMap::new();
    let mut yellow_map: BTreeMap<char, HashSet<&Word>> = BTreeMap::new();

    for word in words.iter() {
        for letter in word.letters.iter() {
            let words_with_letter_in_pos = green_map.entry(letter).or_insert(vec![]);

            words_with_letter_in_pos.push(word);

            let words_with_letter = yellow_map.entry(letter.letter).or_insert(HashSet::new());

            words_with_letter.insert(word);
        }
    }

    let mut scored_words = vec![];

    for word in &words {
        let gs = word.green_score(&green_map);
        let ys = word.yellow_score(&yellow_map);

        scored_words.push((gs, ys, word));
    }

    scored_words.sort();

    for (gs, ys, word) in scored_words.iter().rev() {
        println!("{}: g-{}, y-{}", word.word, gs, ys)
    }

    println!();
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Word {
    word: String,
    letters: Vec<Letter>,
}

impl Word {
    fn new(word: String) -> Self {
        let letters = word
            .chars()
            .enumerate()
            .map(|(i, c)| Letter::new(c, i))
            .collect();
        Self { word, letters }
    }

    fn green_score(&self, green_map: &BTreeMap<&Letter, Vec<&Word>>) -> usize {
        self.letters
            .iter()
            .map(|l| green_map.get(l).map(|v| v.len()).unwrap_or(0))
            .sum()
    }

    fn yellow_score(&self, yellow_map: &BTreeMap<char, HashSet<&Word>>) -> usize {
        let unique_letters = self
            .letters
            .iter()
            .map(|l| l.letter)
            .collect::<HashSet<_>>();

        unique_letters
            .iter()
            .map(|l| yellow_map.get(&l).map(|v| v.len()).unwrap_or(0))
            .sum()
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Letter {
    letter: char,
    position: usize,
}

impl Letter {
    fn new(letter: char, position: usize) -> Self {
        Self { letter, position }
    }
}
