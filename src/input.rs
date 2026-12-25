//! Entrées clavier et souris, et champ de saisie d'une ligne.

use unicode_segmentation::UnicodeSegmentation;

/// Touche, indépendante du terminal comme du navigateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Char(char),
    Ctrl(char),
    Enter,
    Esc,
    Tab,
    BackTab,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    Click { column: u16, row: u16 },
    ScrollUp,
    ScrollDown,
}

/// Champ de texte éditable. Le curseur compte des graphèmes, pas des octets.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct TextInput {
    text: String,
    cursor: usize,
}

impl std::fmt::Debug for TextInput {
    // Le champ peut contenir un mot de passe.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextInput")
            .field("cursor", &self.cursor)
            .finish_non_exhaustive()
    }
}

impl TextInput {
    pub fn new(text: impl Into<String>) -> Self {
        let mut text = text.into();
        text.retain(|c| !c.is_control());
        let cursor = text.graphemes(true).count();
        Self { text, cursor }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn len(&self) -> usize {
        self.text.graphemes(true).count()
    }

    fn offset(&self, position: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .nth(position)
            .map_or(self.text.len(), |(offset, _)| offset)
    }

    /// Insère du texte au curseur ; les caractères de contrôle d'un collage sont ignorés.
    pub fn insert(&mut self, text: &str) {
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        let offset = self.offset(self.cursor);
        self.text.insert_str(offset, &clean);
        let end = offset + clean.len();
        // Recalculé depuis le texte : une insertion peut fusionner avec le graphème voisin.
        self.cursor = self
            .text
            .grapheme_indices(true)
            .take_while(|(start, _)| *start < end)
            .count();
    }

    fn remove(&mut self, position: usize) {
        let (start, end) = (self.offset(position), self.offset(position + 1));
        self.text.replace_range(start..end, "");
    }

    /// Traite une touche d'édition ; renvoie faux si elle ne concerne pas le champ.
    pub fn handle(&mut self, key: Key) -> bool {
        match key {
            Key::Char(c) => self.insert(c.encode_utf8(&mut [0; 4])),
            Key::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.remove(self.cursor);
            }
            Key::Delete => self.remove(self.cursor),
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(self.len()),
            Key::Home | Key::Ctrl('a') => self.cursor = 0,
            Key::End | Key::Ctrl('e') => self.cursor = self.len(),
            Key::Ctrl('u') => {
                self.text.replace_range(..self.offset(self.cursor), "");
                self.cursor = 0;
            }
            Key::Ctrl('w') => {
                let before = &self.text[..self.offset(self.cursor)];
                let start = before
                    .trim_end()
                    .rfind(char::is_whitespace)
                    .map_or(0, |space| {
                        space + before[space..].chars().next().map_or(0, char::len_utf8)
                    });
                self.text.replace_range(start..self.offset(self.cursor), "");
                self.cursor = self.text[..start].graphemes(true).count();
            }
            Key::Backspace => {}
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edition_par_graphemes() {
        let mut input = TextInput::new("caf");
        input.insert("e\u{301}");
        assert_eq!((input.text(), input.cursor()), ("cafe\u{301}", 4));
        input.handle(Key::Backspace);
        assert_eq!((input.text(), input.cursor()), ("caf", 3));
        input.handle(Key::Home);
        input.handle(Key::Delete);
        assert_eq!(input.text(), "af");
        input.handle(Key::Delete);
        input.handle(Key::Delete);
        input.handle(Key::Delete);
        assert_eq!(input.text(), "");
    }

    #[test]
    fn collage_sans_retour_a_la_ligne() {
        let mut input = TextInput::default();
        input.insert("mot de passe\n");
        assert_eq!(input.text(), "mot de passe");
        assert_eq!(TextInput::new("a\0b\n").text(), "ab");
    }

    #[test]
    fn efface_mot_et_debut() {
        let mut input = TextInput::new("un deux\u{a0}trois  ");
        input.handle(Key::Ctrl('w'));
        assert_eq!(input.text(), "un deux\u{a0}");
        input.handle(Key::Ctrl('w'));
        assert_eq!(input.text(), "un ");
        input.handle(Key::Ctrl('u'));
        assert_eq!((input.text(), input.cursor()), ("", 0));
    }
}
