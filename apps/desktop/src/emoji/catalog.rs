//! Local Unicode catalog. Only build the search index on the first query.
//! No font files, images, typed text or recent choices leave the device.
use emojis::{Emoji, SkinTone};
use std::sync::LazyLock;

pub type Glyph = &'static Emoji;
pub const QUICK: &str = "👍 😂 ❤️ 🙌 🔥 🎉 😍 👀 ✅
    😅 👏 🥹 😊 🙏 ✨ 🥳 🤔 🫶
    😭 🤣 😎 😮 🥲 😬 🫡 🤝 💪
    🚀 💯 ⭐ 💜 💛 ☕ 🌱 🌈 💡
    🙂 😢 🥰 😴 😤 🐈 🎯 🐶 👋";
pub const TONES: [(SkinTone, &str); 6] = [
    (SkinTone::Default, "Default"),
    (SkinTone::Light, "Light"),
    (SkinTone::MediumLight, "Medium light"),
    (SkinTone::Medium, "Medium"),
    (SkinTone::MediumDark, "Medium dark"),
    (SkinTone::Dark, "Dark"),
];

pub fn toned(glyph: Glyph, tone: u8) -> Glyph {
    let choice = TONES.get(usize::from(tone)).unwrap_or(&TONES[0]).0;
    glyph.with_skin_tone(choice).unwrap_or(glyph)
}

// The bundled data leads the OS emoji fonts. Version 18 produces missing
// glyphs even on macOS 27. Keep literal text and received events intact.
pub fn available(glyph: &Glyph) -> bool {
    glyph.emoji_version().major() <= 17
}

struct Entry {
    glyph: Glyph,
    words: String,
}

fn normalize(value: &str) -> String {
    value
        .trim()
        .trim_matches(':')
        .to_lowercase()
        .replace(['_', '-', ':'], " ")
}

static INDEX: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    emojis::iter()
        .filter(available)
        .map(|glyph| {
            let mut words = normalize(glyph.name());
            for code in glyph.shortcodes() {
                words.push(' ');
                words.push_str(&normalize(code));
            }
            let aliases = match glyph.as_str() {
                "😂" => " laugh lol happy crying funny",
                "🤣" => " laugh lol funny rofl",
                "🥹" => " happy tears grateful",
                "👍" => " agree like yes approve good",
                "👎" => " disagree dislike no",
                "🙏" => " thank thanks please",
                "🙌" => " celebrate yay",
                "🎉" => " celebrate congratulations yay",
                "❤️" => " love",
                "✅" => " done complete yes",
                "❌" => " cancel no",
                "😭" => " sad tears",
                "💯" => " hundred perfect",
                "🫡" => " salute sir",
                _ => "",
            };
            words.push_str(aliases);
            Entry { glyph, words }
        })
        .collect()
});

pub fn search(value: &str) -> Vec<Glyph> {
    let raw = value.trim().trim_matches(':');
    if let Some(glyph) = emojis::get(raw) {
        return vec![glyph];
    }
    let query = normalize(raw);
    let terms: Vec<_> = query.split_whitespace().collect();
    let mut matches = Vec::new();
    let exact = match query.as_str() {
        "lol" => emojis::get("😂"),
        "rofl" => emojis::get("🤣"),
        _ => emojis::get_by_shortcode(&raw.to_ascii_lowercase()),
    };
    if let Some(exact) = exact {
        matches.push(exact);
    }
    if terms.is_empty() || matches!(raw, "+1" | "-1") {
        return matches;
    }
    let mut prefixes = Vec::new();
    let mut common = Vec::new();
    let mut rest = Vec::new();
    for entry in INDEX.iter() {
        if matches.first() == Some(&entry.glyph) {
            continue;
        }
        if !terms.iter().all(|term| entry.words.contains(term)) {
            continue;
        }
        if entry.words.split_whitespace().any(|word| word == query) {
            matches.push(entry.glyph);
        } else if QUICK.contains(entry.glyph.as_str())
            && entry
                .glyph
                .shortcodes()
                .any(|code| code.starts_with(&query))
        {
            common.push(entry.glyph);
        } else if entry.words.starts_with(&query) {
            prefixes.push(entry.glyph);
        } else {
            rest.push(entry.glyph);
        }
    }
    common.sort_by_cached_key(|glyph| {
        glyph
            .shortcodes()
            .filter(|code| code.starts_with(&query))
            .map(str::len)
            .min()
    });
    matches.extend(common);
    matches.extend(prefixes);
    matches.extend(rest);
    matches
}

/// Shortcode completion uses byte offsets, like Iced's text editor. Only
/// consider a short final token so editing a long draft stays inexpensive.
pub fn token(text: &str, column: usize) -> Option<&str> {
    let before = text.get(..column)?;
    let begin = before.ceil_char_boundary(before.len().saturating_sub(66));
    let tail = &before[begin..];
    let start = tail
        .rfind(char::is_whitespace)
        .map_or(0, |n| n + tail[n..].chars().next().unwrap().len_utf8());
    if start == 0 && begin != 0 {
        return None;
    }
    let token = tail[start..].strip_prefix(':')?;
    let code = token.strip_suffix(':').unwrap_or(token);
    (code.len() >= 2
        && code.len() <= 64
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-')))
    .then_some(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_and_search() {
        assert!(emojis::iter().filter(available).count() > 1800);
        assert_eq!(QUICK.split_whitespace().filter_map(emojis::get).count(), 45);
        for (term, result) in [
            (":thumbsup:", "👍"),
            ("Thumbs UP", "👍"),
            ("+1", "👍"),
            ("-1", "👎"),
            ("❤️", "❤️"),
            ("flag india", "🇮🇳"),
            ("lol", "😂"),
            ("hea", "❤️"),
        ] {
            assert_eq!(search(term).first().unwrap().as_str(), result, "{term}");
        }
        assert_eq!(toned(search("thumbsup")[0], 5).as_str(), "👍🏿");
        assert_eq!(toned(search("heart")[0], 99).as_str(), "❤️");
        assert!(search("impossibleeeee").is_empty());
    }

    #[test]
    fn only_complete_shortcodes_at_word_boundaries() {
        for s in ["sample:joy", "https://host", "12:37", "hello :x", ":weird*"] {
            assert!(token(s, s.len()).is_none(), "{s}");
        }
        let s = "👋🏼 :smile:";
        assert_eq!(token(s, s.len()), Some("smile:"));
        assert_eq!(token(s, s.len() - 1), Some("smile"));
        assert_eq!(token(s, 2), None);
    }
}
