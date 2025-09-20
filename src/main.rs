use std::{
    collections::{BTreeMap, HashSet},
    fs::read_to_string,
    io, vec,
};

const WORD_FILE: &'static str = "./data/valid_words.txt";

fn main() {
    let mut words = vec![];

    for line in read_to_string(WORD_FILE).unwrap().lines() {
        let word = line.trim().to_owned();

        let word = Word::new(word);

        words.push(word);
    }

    let mut green_map: BTreeMap<Letter, Vec<Word>> = BTreeMap::new();
    let mut yellow_map: BTreeMap<char, HashSet<Word>> = BTreeMap::new();

    make_maps(&words, &mut green_map, &mut yellow_map);

    print_top_words(&words, &green_map, &yellow_map);

    let stdin = io::stdin();

    let mut rules = vec![];

    for line in stdin.lines() {
        let line = line.unwrap();

        let line_components: Vec<&str> = line.split(' ').collect();
        let guess = line_components[0];
        let result = line_components[1];

        let mut new_rules = vec![];
        for (i, (g, r)) in guess.chars().zip(result.chars()).enumerate() {
            let rule = match r {
                'g' => Rules::Grey(g),
                'y' => Rules::Yellow(g),
                'G' => Rules::Green(Letter {
                    letter: g,
                    position: i,
                }),
                _ => panic!("Invalid result try again"),
            };

            new_rules.push(rule);
        }

        if new_rules.iter().all(|r| matches!(r, Rules::Green(..))) {
            println!("You win!");
            return;
        }

        rules.extend(new_rules);
        println!("{:?}", rules);

        let words = apply_rules(&rules, &words);

        make_maps(&words, &mut green_map, &mut yellow_map);

        print_top_words(&words, &green_map, &yellow_map);
        println!();
    }
}

fn make_maps(
    words: &Vec<Word>,
    green_map: &mut BTreeMap<Letter, Vec<Word>>,
    yellow_map: &mut BTreeMap<char, HashSet<Word>>,
) {
    green_map.clear();
    yellow_map.clear();

    for word in words.iter() {
        for letter in word.letters.iter() {
            let words_with_letter_in_pos = green_map.entry(letter.clone()).or_insert(vec![]);

            words_with_letter_in_pos.push(word.clone());

            let words_with_letter = yellow_map.entry(letter.letter).or_insert(HashSet::new());

            words_with_letter.insert(word.clone());
        }
    }
}

fn apply_rules(rules: &Vec<Rules>, words: &Vec<Word>) -> Vec<Word> {
    let mut new_words = vec![];

    let grey_rules: Vec<&char> = rules
        .iter()
        .filter(|r| matches!(r, Rules::Grey(..)))
        .map(|r| if let Rules::Grey(c) = r { c } else { panic!() })
        .collect();

    let green_rules: Vec<&Letter> = rules
        .iter()
        .filter(|r| matches!(r, Rules::Green(..)))
        .map(|r| if let Rules::Green(l) = r { l } else { panic!() })
        .collect();

    let yellow_rules: Vec<&char> = rules
        .iter()
        .filter(|r| matches!(r, Rules::Yellow(..)))
        .map(|r| {
            if let Rules::Yellow(c) = r {
                c
            } else {
                panic!()
            }
        })
        .collect();

    for word in words {
        if !word.fits_rules(&grey_rules, &green_rules, &yellow_rules) {
            continue;
        }

        new_words.push(word.clone());
    }

    return new_words;
}

fn print_top_words(
    words: &Vec<Word>,
    green_map: &BTreeMap<Letter, Vec<Word>>,
    yellow_map: &BTreeMap<char, HashSet<Word>>,
) {
    let mut scored_words = vec![];

    for word in words {
        let gs = word.green_score(&green_map);
        let ys = word.yellow_score(&yellow_map);

        scored_words.push((gs, ys, word));
    }

    scored_words.sort();

    let guess_count = 10;
    println!("Top {} of {}", guess_count, words.len());

    for (gs, ys, word) in scored_words.iter().rev().take(guess_count) {
        println!("{}: g-{}, y-{}", word.word, gs, ys)
    }
    println!();
}

#[derive(Debug)]
enum Rules {
    Grey(char),
    Yellow(char),
    Green(Letter),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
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

    fn green_score(&self, green_map: &BTreeMap<Letter, Vec<Word>>) -> usize {
        self.letters
            .iter()
            .map(|l| green_map.get(l).map(|v| v.len()).unwrap_or(0))
            .sum()
    }

    fn yellow_score(&self, yellow_map: &BTreeMap<char, HashSet<Word>>) -> usize {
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

    fn fits_rules(
        &self,
        grey_rules: &Vec<&char>,
        green_rules: &Vec<&Letter>,
        yellow_rules: &Vec<&char>,
    ) -> bool {
        // reject grey match
        for c in grey_rules {
            for letter in &self.letters {
                if letter.letter != **c {
                    continue;
                }

                if green_rules.iter().any(|l| *l == letter) {
                    continue;
                }

                return false;
            }
        }

        // reject green mismatch
        for Letter { letter, position } in green_rules {
            if self.letters[*position].letter != *letter {
                return false;
            }
        }

        // filter yellow mismatch
        for c in yellow_rules {
            if self.letters.iter().all(|l| l.letter != **c) {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct Letter {
    letter: char,
    position: usize,
}

impl Letter {
    fn new(letter: char, position: usize) -> Self {
        Self { letter, position }
    }
}
