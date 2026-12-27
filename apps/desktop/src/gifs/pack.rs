//! Generated from the original vector scenes in examples/gif_pack/.
use super::*;
pub struct Loop {
    pub title: &'static str,
    pub tags: &'static str,
    pub bytes: &'static [u8],
}
macro_rules! reaction {
    ($name:literal, $title:literal, $tags:literal) => {
        Loop {
            title: $title,
            tags: $tags,
            bytes: include_bytes!(concat!("../../assets/gifs/", $name, ".gif")),
        }
    };
}

pub const LOOPS: &[Loop] = &[
    reaction!("love", "Love", "heart pink thanks thank you adore"),
    reaction!(
        "cheers",
        "Cheers",
        "celebrate party star yay happy confetti congrats congratulations"
    ),
    reaction!("laugh", "Laugh", "lol tears funny haha rofl happy face"),
    reaction!("peek", "Watching", "eyes peek look see curious blink"),
    reaction!(
        "done",
        "Done",
        "yes good great nice agree check ok approve green"
    ),
    reaction!("coffee", "Coffee", "morning tea cup break hello hi drink"),
    reaction!(
        "wow",
        "Wow",
        "amazing surprised planet star space cute orbit"
    ),
    reaction!("hi", "Hello", "hi hey bye wave waving greetings friend"),
    reaction!("sad", "Sad", "cry blue tears rain sorry miss hurt"),
    reaction!(
        "dream",
        "Good night",
        "sleep dream moon sleepy tired nap night"
    ),
    reaction!(
        "typing",
        "Thinking",
        "wait dots typing loading chat hmm thinking"
    ),
    reaction!(
        "launch",
        "Let's go",
        "launch rocket space ship excited yay flight"
    ),
];

pub fn results(query: &str) -> Vec<Item> {
    LOOPS
        .iter()
        .filter(|r| {
            query
                .split_whitespace()
                .all(|word| r.title.to_lowercase().contains(word) || r.tags.contains(word))
        })
        .map(|r| Item {
            title: r.title.into(),
            source: Source::Pack(r.bytes),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_and_decode_every_loop() {
        assert_eq!(results("rocket")[0].title, "Let's go");
        assert!(results("pink heart").len() == 1);
        for item in LOOPS {
            assert!(item.bytes.len() < 200_000);
            let preview = Preview::decode(item.bytes, true).unwrap();
            let clip = preview.clip.unwrap();
            assert_eq!(clip.frames.len(), 24);
            assert!(clip.frames.iter().all(|f| f.delay.as_millis() == 70));
        }
    }
}
