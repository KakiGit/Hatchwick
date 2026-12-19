//! Cute pet-name generator using an order-2 Markov chain with backoff.
//!
//! The chain is trained on a small on-theme corpus of short pet names. Higher
//! order transitions preserve familiar letter chunks; order-1 transitions
//! provide backoff when a new context is unseen, following the standard
//! Katz-style backoff approach used by procedural name generators.

use std::collections::HashMap;

use crate::rng::Rng;

const CORPUS: &[&str] = &[
    "mochi",
    "momo",
    "milo",
    "luna",
    "coco",
    "piko",
    "kiki",
    "lulu",
    "mimi",
    "bobo",
    "toto",
    "yuzu",
    "suki",
    "sora",
    "nori",
    "tofu",
    "miso",
    "dango",
    "pudding",
    "custard",
    "maple",
    "clover",
    "lucky",
    "nana",
    "cinnamon",
    "nutmeg",
    "ginger",
    "pepper",
    "sesame",
    "chestnut",
    "acorn",
    "pumpkin",
    "button",
    "thimble",
    "doodle",
    "sketch",
    "pixel",
    "byte",
    "poppy",
    "pippin",
    "willow",
    "daisy",
    "rosie",
    "peanut",
    "biscuit",
    "pebble",
    "muffin",
    "noodle",
    "waffle",
    "pickle",
    "hazel",
    "juniper",
    "sage",
    "basil",
    "olive",
    "mango",
    "peach",
    "kiwi",
    "berry",
    "cherry",
    "honey",
    "bubble",
    "sparkle",
    "twinkle",
    "sunny",
    "comet",
    "nova",
    "clementine",
    "marble",
    "truffle",
    "bramble",
    "fennel",
    "mallow",
    "plum",
    "fig",
    "jelly",
    "bean",
    "toast",
    "crumb",
    "moss",
    "fern",
    "reed",
    "lark",
];

#[derive(Default)]
struct Chain {
    starts: Vec<[char; 2]>,
    order2: HashMap<(char, char), Vec<Option<char>>>,
    order1: HashMap<char, Vec<Option<char>>>,
}

impl Chain {
    fn trained() -> Self {
        let mut chain = Self::default();
        for name in CORPUS {
            let chars: Vec<char> = name.chars().collect();
            if chars.len() < 2 {
                continue;
            }
            chain.starts.push([chars[0], chars[1]]);
            for window in chars.windows(3) {
                chain
                    .order2
                    .entry((window[0], window[1]))
                    .or_default()
                    .push(Some(window[2]));
            }
            let last = (chars[chars.len() - 2], chars[chars.len() - 1]);
            chain.order2.entry(last).or_default().push(None);
            for window in chars.windows(2) {
                chain
                    .order1
                    .entry(window[0])
                    .or_default()
                    .push(Some(window[1]));
            }
            chain
                .order1
                .entry(chars[chars.len() - 1])
                .or_default()
                .push(None);
        }
        chain
    }

    fn generate(&self, rng: &mut Rng) -> Option<String> {
        let start = pick(&self.starts, rng)?;
        let mut word = vec![start[0], start[1]];
        while word.len() < 8 {
            let len = word.len();
            let context = (word[len - 2], word[len - 1]);
            let options = self
                .order2
                .get(&context)
                .or_else(|| self.order1.get(&context.1))?;
            match pick(options, rng)? {
                Some(ch) => word.push(ch),
                None => break,
            }
        }
        let word: String = word.into_iter().collect();
        valid(&word).then(|| capitalize(&word))
    }
}

fn pick<T: Copy>(items: &[T], rng: &mut Rng) -> Option<T> {
    if items.is_empty() {
        None
    } else {
        Some(items[rng.range(items.len() as u64) as usize])
    }
}

fn valid(word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    if !(4..=8).contains(&chars.len()) || !chars.iter().all(|ch| ch.is_ascii_lowercase()) {
        return false;
    }
    if !chars
        .iter()
        .any(|&ch| matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y'))
    {
        return false;
    }
    if chars.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]) {
        return false;
    }
    if chars.len() >= 2 && chars[chars.len() - 1] == chars[chars.len() - 2] {
        return false;
    }
    let mut consonants = 0;
    for &ch in &chars {
        if matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') {
            consonants = 0;
        } else {
            consonants += 1;
            if consonants > 2 {
                return false;
            }
        }
    }
    let bigrams: Vec<(char, char)> = chars.windows(2).map(|w| (w[0], w[1])).collect();
    !bigrams.iter().enumerate().any(|(index, pair)| {
        bigrams[index + 1..]
            .iter()
            .filter(|other| *other == pair)
            .count()
            > 1
    })
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

/// Return up to `count` unique cute name suggestions for the given seed.
pub fn suggestions(seed: u64, count: usize) -> Vec<String> {
    let chain = Chain::trained();
    let mut rng = Rng::from_seed(seed);
    let mut names: Vec<String> = Vec::with_capacity(count);
    let mut attempts = 0;
    while names.len() < count && attempts < count.max(1) * 128 {
        attempts += 1;
        if let Some(name) = chain.generate(&mut rng)
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    // Deterministic fallback if a tiny corpus path somehow runs dry.
    for name in CORPUS {
        if names.len() >= count {
            break;
        }
        let fallback = capitalize(name);
        if !names.contains(&fallback) {
            names.push(fallback);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_are_deterministic_and_cute_shaped() {
        let first = suggestions(42, 3);
        let second = suggestions(42, 3);
        assert_eq!(first, second);
        assert_eq!(first.len(), 3);
        for name in &first {
            assert!((3..=8).contains(&name.chars().count()), "{name}");
            assert!(
                name.chars().next().is_some_and(char::is_uppercase),
                "{name}"
            );
            assert!(
                name.chars().skip(1).all(|ch| ch.is_ascii_lowercase()),
                "{name}"
            );
        }
    }

    #[test]
    fn different_seeds_give_different_sets() {
        let a = suggestions(1, 4);
        let b = suggestions(999, 4);
        assert_ne!(a, b);
    }
}
