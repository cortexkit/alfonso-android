//! Finding a model by some letters, without regard to capitals and accents.

/// The letters as they are compared.
pub(crate) fn plain(text: &str) -> String {
    let small = text.chars().flat_map(char::to_lowercase);
    small.filter_map(without_accent).collect()
}

/// `None` for a sign that only stands over the letter before it.
fn without_accent(letter: char) -> Option<char> {
    Some(match letter {
        '\u{300}'..='\u{36f}' => return None,
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        letter => letter,
    })
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn capitals_and_accents_make_no_difference() {
        assert_eq!(plain("Éclair MÜNCHEN"), "eclair munchen");
        // The same letter in two signs.
        assert_eq!(plain("E\u{301}clair"), "eclair");
        assert_eq!(plain("GPT-6.1 Sol"), "gpt-6.1 sol");
    }
}
