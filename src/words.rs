use imara_diff::TokenSource;

// Custom tokenizer for imara that follows jujutsu word diffing logic.
pub(crate) struct Words<'a>(pub &'a str);

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let bytes = self.0.as_bytes();
        let first = *bytes.first()?;

        // Same word-byte definition as jj's is_word_byte():
        // https://github.com/jj-vcs/jj/blob/8cb11061a9bbe1dbf9331c206e844284e0ccdd28/core/src/diff.rs#L44-L52
        let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80;

        let len = if is_word(first) {
            bytes
                .iter()
                .position(|&b| !is_word(b))
                .unwrap_or(bytes.len())
        } else {
            1
        };
        let (token, rest) = self.0.split_at(len);
        self.0 = rest;
        Some(token)
    }
}

impl<'a> TokenSource for Words<'a> {
    type Token = &'a str;

    type Tokenizer = Self;

    fn tokenize(&self) -> Self::Tokenizer {
        Words(self.0)
    }

    fn estimate_tokens(&self) -> u32 {
        (self.0.len() / 3) as u32
    }
}
