//! Turkish text helpers shared by search, the glossary and sorting.

/// Lower case without Turkish letters, so a query typed on any keyboard
/// finds the text: `İ`, `I`, `ı` all become `i`, `ş` becomes `s` and so on.
pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ı' => 'i',
            'ş' => 's',
            'ğ' => 'g',
            'ü' => 'u',
            'ö' => 'o',
            'ç' => 'c',
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            other => other,
        })
        // `İ` lowercases to `i` plus a combining dot.
        .filter(|c| *c != '\u{307}')
        .collect()
}

/// A key that sorts words in Turkish alphabetical order: `c` < `ç` < `d`,
/// `h` < `ı` < `i`, `I` lowercases to `ı` and `İ` to `i`.
pub(crate) fn turkish_sort_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    for c in text.chars() {
        let lower = match c {
            'I' => 'ı',
            'İ' => 'i',
            other => other.to_lowercase().next().unwrap_or(other),
        };
        // A Turkish letter sorts right after its base letter.
        let (base, after) = match lower {
            'ç' => ('c', true),
            'ğ' => ('g', true),
            'ı' => ('h', true),
            'ö' => ('o', true),
            'ş' => ('s', true),
            'ü' => ('u', true),
            other => (other, false),
        };
        key.push(base);
        if after {
            key.push('\u{10FFFF}');
        }
    }
    key
}

/// Whether `stem` (folded) starts a word in `text` (folded).
pub(crate) fn starts_word(text: &str, stem: &str) -> Option<usize> {
    text.match_indices(stem).map(|(at, _)| at).find(|&at| {
        !text[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_in_turkish_order() {
        let mut words = [
            "şema",
            "uyarlayıcı",
            "ıslak",
            "çember",
            "İş",
            "Ön",
            "cep",
            "ister",
            "hız",
            "sınıf",
            "üye",
            "dal",
            "Ödeme",
        ];
        words.sort_by_key(|word| turkish_sort_key(word));
        assert_eq!(
            words,
            [
                "cep",
                "çember",
                "dal",
                "hız",
                "ıslak",
                "ister",
                "İş",
                "Ödeme",
                "Ön",
                "sınıf",
                "şema",
                "uyarlayıcı",
                "üye"
            ]
        );
    }

    #[test]
    fn stems_match_only_at_word_starts() {
        let text = fold("Kimlik hizmetine giden SDK'sını");
        assert_eq!(starts_word(&text, "kimlik hizmet"), Some(0));
        assert_eq!(starts_word(&text, "sdk"), Some(23));
        assert_eq!(starts_word(&text, "hizmet"), Some(7));
        assert_eq!(starts_word(&text, "izmet"), None);
    }
}
