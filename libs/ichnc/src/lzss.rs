use std::str::from_utf8;

#[derive(Debug)]
enum Token {
    Char(char),
    Offset(usize, usize)
}

struct LZSS {
    search_buffer_len: usize,
    lookahead_buffer_len: usize
}

impl LZSS {
    pub fn new(search_buffer_len: usize, lookahead_buffer_len: usize) -> Self {
        Self { search_buffer_len, lookahead_buffer_len }
    }

    pub fn compress(&self, data: &str) -> Vec<Token> {
        let data = data.to_string();

        let mut tokens: Vec<Token> = Vec::new();

        let end = data.len() - 1;

        let mut search_buffer = "".to_string();
        let mut pos = 0;

        while pos <= end {
            let _len = pos + self.lookahead_buffer_len;
            let lookahead_buffer = if _len < data.len() { &data[pos.._len] } else { &data[pos..] };
            let _match = Self::get_match(&search_buffer, lookahead_buffer);

            match _match {
                Some(_match) => {
                    let (offset, len, chars) = _match;

                    if len < 3 {
                        for char in chars.chars() {
                            tokens.push(Token::Char(char))
                        }
                    } else {
                        tokens.push(Token::Offset(offset, len));
                    }

                    pos += len;

                    search_buffer += &chars;
                }
                None => {
                    let char = lookahead_buffer.chars().next().unwrap_or_default();

                    tokens.push(Token::Char(char));

                    pos += 1;

                    search_buffer.push(char);
                }
            }

            if search_buffer.len() >= self.search_buffer_len {
                search_buffer = search_buffer.to_string()[search_buffer.len() - self.search_buffer_len..].to_string()
            }
        }

        tokens
    }

    fn get_match(buffer: &str, lookahead_buffer: &str) -> Option<(usize, usize, String)> {
        let Some(char) = lookahead_buffer.chars().next() else {
            return None
        };

        if !buffer.contains(char) {
            return None
        }

        let mut offset = 0;
        let mut len = 0;

        let mut matched_chars = String::new();

        let search = buffer.as_bytes();
        let lookahead = lookahead_buffer.as_bytes();

        let mut end = lookahead.len();

        while end > 0 {
            let chars = &lookahead[..end];
            if let Some(pos) = search.windows(chars.len())
                .enumerate().rfind(|(_, window)| *window == chars).map(|(i, _)| i) {

                len = chars.len();
                matched_chars = String::from_utf8_lossy(chars).into_owned();
                offset = search.len() - pos;

                if pos + chars.len() == search.len() {
                    let mut cursor = end;
                    while cursor + chars.len() <= lookahead.len() {
                        if &lookahead[cursor..(cursor + chars.len())] != chars {
                            break;
                        }

                        matched_chars.push_str(
                            from_utf8(chars).unwrap_or_default()
                        );

                        cursor += chars.len();
                        len = matched_chars.len();
                    }
                }

                break
            }

            end -= 1;
        }

        Some((offset, len, matched_chars))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_match() {
        let result = LZSS::get_match("abc", "abed");

        assert_eq!(result, Some((3, 3, "abc".to_string())));

        let result = LZSS::get_match("abc", "def");

        assert_eq!(result, None);
    }

    #[test]
    fn test_compress() {
        let lzss = LZSS::new(100, 100);
        let result = lzss.compress("The quick brown fox jumps over the lazy dog. The quick brown fox is very quick.");

        for token in result {
            match token {
                Token::Char(char) => {
                    println!("{char}");
                }
                Token::Offset(offset, len) => {
                    println!("({}, {})", offset, len);
                }
            }
        }
    }
}