//! The search field in the Mac look's title bar (this build's own): the list shows the downloads
//! whose file name has every word typed, whatever the case and the accents ("phim hai" finds
//! "PHIM HÀI"). Pure logic; the field is macOS's own (unix.rs `native_toolbar`).

#[derive(Default)]
pub struct Search {
    typed: String,
    words: Vec<String>,
}

impl Search {
    /// Look for `typed`; whether that is something else than before.
    pub fn set(&mut self, typed: String) -> bool {
        if self.typed == typed {
            return false;
        }
        self.words = plain(&typed).split_whitespace().map(Into::into).collect();
        self.typed = typed;
        true
    }

    pub fn on(&self) -> bool {
        !self.words.is_empty()
    }

    pub fn finds(&self, name: &str) -> bool {
        let name = plain(name);
        self.words.iter().all(|w| name.contains(w))
    }
}

/// `s` in small letters without accents.
fn plain(s: &str) -> String {
    const LETTERS: [(&str, char); 7] = [
        ("àáảãạăằắẳẵặâầấẩẫậäå", 'a'),
        ("đ", 'd'),
        ("èéẻẽẹêềếểễệë", 'e'),
        ("ìíỉĩịîï", 'i'),
        ("òóỏõọôồốổỗộơờớởỡợö", 'o'),
        ("ùúủũụưừứửữựûü", 'u'),
        ("ỳýỷỹỵ", 'y'),
    ];
    s.chars()
        .flat_map(char::to_lowercase)
        // An accent of its own, after its letter (the names of files copied from an older Mac).
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c.is_ascii() {
            true => c,
            false => LETTERS
                .iter()
                .find(|(all, _)| all.contains(c))
                .map_or(c, |l| l.1),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_whatever_the_case_and_the_accents() {
        let mut s = Search::default();
        assert!(!s.on());
        assert!(s.set("  phim hai ".into()));
        assert!(!s.set("  phim hai ".into()));
        assert!(s.on());
        assert!(s.finds("PHIM SITCOM HÀI HƯỚC HAY NHẤT 2027.mp4"));
        assert!(!s.finds("Phim hành động.mp4"));
        s.set("Độc".into());
        assert!(s.finds("TA LA CHO SOI - Hai doc thoai.mp4"));
        // Its accents written apart (ộ as o, a dot under it, a hat).
        assert!(s.finds("Hài đo\u{323}\u{302}c thoại.mp4"));
        s.set("   ".into());
        assert!(!s.on());
    }
}
