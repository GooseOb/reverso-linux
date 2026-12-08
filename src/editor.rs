pub const MAX_TEXT: usize = 4096;

/// Letters, digits and underscores form a "word" for keyboard and mouse
/// navigation. Everything else (spaces, punctuation, symbols) is a separator.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[derive(Default)]
pub struct Editor {
    pub text: String,
    pub cursor: usize,
    pub anchor: usize,
    /// Horizontal scroll in logical pixels.
    pub scroll: f64,
}

impl Editor {
    pub fn set_text(&mut self, text: &str) {
        self.text = text.chars().take(MAX_TEXT).collect();
        self.cursor = self.text.len();
        self.anchor = self.cursor;
        self.scroll = 0.0;
    }

    fn clamp(&self, mut i: usize) -> usize {
        i = i.min(self.text.len());
        while i > 0 && !self.text.is_char_boundary(i) {
            i -= 1;
        }
        i
    }

    pub fn prev(&self, i: usize) -> usize {
        self.text[..self.clamp(i)]
            .char_indices()
            .next_back()
            .map_or(0, |(j, _)| j)
    }

    pub fn next(&self, i: usize) -> usize {
        let i = self.clamp(i);
        self.text[i..]
            .chars()
            .next()
            .map_or(self.text.len(), |c| i + c.len_utf8())
    }

    /// Beginning of the word before `i`, skipping over separators first.
    pub fn prev_word(&self, i: usize) -> usize {
        let mut i = self.clamp(i);
        if i > 0 {
            i = self.prev(i);
        }
        while i > 0 {
            let c = self.text[..i].chars().next_back().unwrap();
            if is_word_char(c) {
                break;
            }
            i = self.prev(i);
        }
        while i > 0 {
            let c = self.text[..i].chars().next_back().unwrap();
            if !is_word_char(c) {
                break;
            }
            i = self.prev(i);
        }
        i
    }

    /// Beginning of the word after `i`, skipping the rest of the current word
    /// and any separators.
    pub fn next_word(&self, i: usize) -> usize {
        let mut i = self.clamp(i);
        while i < self.text.len() {
            let c = self.text[i..].chars().next().unwrap();
            if !is_word_char(c) {
                break;
            }
            i = self.next(i);
        }
        while i < self.text.len() {
            let c = self.text[i..].chars().next().unwrap();
            if is_word_char(c) {
                break;
            }
            i = self.next(i);
        }
        i
    }

    /// Range of the word (or separator run) under `i`, for double-click
    /// selection.
    pub fn word_at(&self, i: usize) -> (usize, usize) {
        let len = self.text.len();
        if len == 0 {
            return (0, 0);
        }
        let mut i = self.clamp(i);
        if i == len {
            i = self.prev(i);
        } else if i > 0 {
            let cur = self.text[i..].chars().next().unwrap();
            let prev = self.text[..i].chars().next_back().unwrap();
            // A click just after a word selects that word, not the following space.
            if is_word_char(prev) && !is_word_char(cur) {
                i = self.prev(i);
            }
        }
        let word = is_word_char(self.text[i..].chars().next().unwrap());

        let mut start = i;
        while start > 0 {
            let c = self.text[..start].chars().next_back().unwrap();
            if is_word_char(c) != word {
                break;
            }
            start = self.prev(start);
        }
        let mut end = i;
        while end < len {
            let c = self.text[end..].chars().next().unwrap();
            if is_word_char(c) != word {
                break;
            }
            end = self.next(end);
        }
        (start, end)
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        if self.anchor == self.cursor {
            None
        } else if self.anchor < self.cursor {
            Some((self.anchor, self.cursor))
        } else {
            Some((self.cursor, self.anchor))
        }
    }

    fn delete_selection(&mut self) -> bool {
        if let Some((a, b)) = self.selection() {
            self.text.replace_range(a..b, "");
            self.cursor = a;
            self.anchor = a;
            true
        } else {
            false
        }
    }

    pub fn insert(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        self.delete_selection();
        // Single-line field: newlines become spaces.
        let clean: String = s
            .chars()
            .map(|c| {
                if c == '\n' || c == '\r' || c == '\t' {
                    ' '
                } else {
                    c
                }
            })
            .filter(|c| !c.is_control())
            .collect();
        if clean.is_empty() {
            return;
        }
        let room = MAX_TEXT.saturating_sub(self.text.len());
        if room == 0 {
            return;
        }
        let mut take = 0;
        for (i, c) in clean.char_indices() {
            let next = i + c.len_utf8();
            if next > room {
                break;
            }
            take = next;
        }
        if take == 0 {
            return;
        }
        self.text.insert_str(self.cursor, &clean[..take]);
        self.cursor += take;
        self.anchor = self.cursor;
    }

    pub fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let p = self.prev(self.cursor);
        self.text.replace_range(p..self.cursor, "");
        self.cursor = p;
        self.anchor = p;
    }

    pub fn delete(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor >= self.text.len() {
            return;
        }
        let n = self.next(self.cursor);
        self.text.replace_range(self.cursor..n, "");
    }

    pub fn left(&mut self, extend: bool) {
        if !extend {
            if let Some((a, _)) = self.selection() {
                self.cursor = a;
                self.anchor = a;
                return;
            }
        }
        self.cursor = self.prev(self.cursor);
        if !extend {
            self.anchor = self.cursor;
        }
    }

    pub fn right(&mut self, extend: bool) {
        if !extend {
            if let Some((_, b)) = self.selection() {
                self.cursor = b;
                self.anchor = b;
                return;
            }
        }
        self.cursor = self.next(self.cursor);
        if !extend {
            self.anchor = self.cursor;
        }
    }

    pub fn left_word(&mut self, extend: bool) {
        if !extend {
            if let Some((a, _)) = self.selection() {
                self.cursor = a;
                self.anchor = a;
                return;
            }
        }
        self.cursor = self.prev_word(self.cursor);
        if !extend {
            self.anchor = self.cursor;
        }
    }

    pub fn right_word(&mut self, extend: bool) {
        if !extend {
            if let Some((_, b)) = self.selection() {
                self.cursor = b;
                self.anchor = b;
                return;
            }
        }
        self.cursor = self.next_word(self.cursor);
        if !extend {
            self.anchor = self.cursor;
        }
    }

    pub fn home(&mut self, extend: bool) {
        self.cursor = 0;
        if !extend {
            self.anchor = 0;
        }
    }

    pub fn end(&mut self, extend: bool) {
        self.cursor = self.text.len();
        if !extend {
            self.anchor = self.cursor;
        }
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    pub fn select_word(&mut self, i: usize) {
        let (a, b) = self.word_at(i);
        self.anchor = a;
        self.cursor = b;
    }

    pub fn selected_text(&self) -> Option<String> {
        self.selection().map(|(a, b)| self.text[a..b].to_string())
    }

    pub fn copy(&self) -> String {
        self.selected_text().unwrap_or_else(|| self.text.clone())
    }

    pub fn cut(&mut self) -> String {
        let out = self.copy();
        if self.selection().is_some() {
            self.delete_selection();
        } else {
            self.text.clear();
            self.cursor = 0;
            self.anchor = 0;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Editor;

    fn editor(text: &str) -> Editor {
        let mut e = Editor::default();
        e.set_text(text);
        e
    }

    #[test]
    fn word_movement() {
        let e = editor("hello, brave world");
        assert_eq!(e.next_word(0), 7);
        assert_eq!(e.next_word(3), 7);
        assert_eq!(e.next_word(7), 13);
        assert_eq!(e.next_word(e.text.len()), e.text.len());
        assert_eq!(e.prev_word(e.text.len()), 13);
        assert_eq!(e.prev_word(15), 13);
        assert_eq!(e.prev_word(13), 7);
        assert_eq!(e.prev_word(0), 0);
    }

    #[test]
    fn word_selection() {
        let mut e = editor("hello world");
        e.select_word(2);
        assert_eq!(e.selected_text().as_deref(), Some("hello"));
        e.select_word(8);
        assert_eq!(e.selected_text().as_deref(), Some("world"));
        e.select_word(5);
        assert_eq!(e.selected_text().as_deref(), Some("hello"));
        e.select_word(e.text.len());
        assert_eq!(e.selected_text().as_deref(), Some("world"));
    }

    #[test]
    fn word_movement_is_utf8_safe() {
        let mut e = editor("Привет, мир!");
        assert_eq!(e.next_word(0), 14);
        assert_eq!(e.prev_word(e.text.len()), 14);
        e.select_word(1);
        assert_eq!(e.selected_text().as_deref(), Some("Привет"));
        e.select_word(16);
        assert_eq!(e.selected_text().as_deref(), Some("мир"));
    }

    #[test]
    fn word_selection_with_shift() {
        let mut e = editor("one two three");
        e.left_word(false);
        assert_eq!(e.cursor, 8);
        e.left_word(true);
        assert_eq!(e.cursor, 4);
        assert_eq!(e.selected_text().as_deref(), Some("two "));
        e.left_word(true);
        assert_eq!(e.selected_text().as_deref(), Some("one two "));
    }
}
