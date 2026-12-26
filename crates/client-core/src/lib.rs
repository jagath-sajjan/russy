pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

#[derive(Default, Clone, PartialEq, Eq)]
pub enum Section {
    #[default]
    Home,
    Direct,
    Space(String),
}

impl Section {
    pub fn includes(&self, direct: bool, id: &str, children: &[String]) -> bool {
        match self {
            Self::Home => true,
            Self::Direct => direct,
            Self::Space(parent) => parent != id && children.iter().any(|c| c == id),
        }
    }
}

/// Show the newest page unless the reader has explicitly stepped back.
pub fn page(len: usize, back: usize) -> std::ops::Range<usize> {
    let end = len.saturating_sub(back).max(len.min(60));
    end.saturating_sub(60)..end
}

#[cfg(test)]
mod navigation_tests {
    use super::*;
    #[test]
    fn membership() {
        let group = Section::Space("s".into());
        let kids = ["s".into(), "a".into()];
        assert!(!group.includes(false, "s", &kids));
        assert!(group.includes(false, "a", &kids));
        assert!(!Section::Direct.includes(false, "a", &kids));
    }
    #[test]
    fn bound_visible_items() {
        assert_eq!(page(500, 0), 440..500);
        assert_eq!(page(500, 60), 380..440);
        assert_eq!(page(15, 999), 0..15);
    }
}
