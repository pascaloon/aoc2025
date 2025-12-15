#[derive(Debug, Clone)]
pub struct CharMap<'a> {
    data: &'a str,
    pub width: usize,
    pub height: usize,
    stride: usize,
}

impl<'a> CharMap<'a> {
    pub fn new(data: &'a str) -> Self {
        let first_line_end = data.find('\n').unwrap_or(data.len());
        let width = if data.as_bytes().get(first_line_end.saturating_sub(1)) == Some(&b'\r') {
            first_line_end - 1
        } else {
            first_line_end
        };

        let stride = first_line_end + 1; // +1 for the \n char
        let height = (data.len() + 1) / stride;

        Self {
            data,
            width,
            height,
            stride,
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<char> {
        if x < 0 || y < 0 {
            return None;
        }
        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return None;
        }

        let index = y * self.stride + x;
        self.data[index..].chars().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_charmap_basic() {
        let input = "abc\ndef";
        let map = CharMap::new(input);
        assert_eq!(map.width, 3);
        assert_eq!(map.height, 2);
        assert_eq!(map.get(0, 0), Some('a'));
        assert_eq!(map.get(2, 0), Some('c'));
        assert_eq!(map.get(0, 1), Some('d'));
        assert_eq!(map.get(2, 1), Some('f'));
        assert_eq!(map.get(3, 0), None);
        assert_eq!(map.get(0, 2), None);
    }

    #[test]
    fn test_charmap_crlf() {
        let input = "abc\r\ndef\r\n";
        let map = CharMap::new(input);
        assert_eq!(map.width, 3);
        // height calc is tricky with trailing newline logic, for now simple logic
        // Let's rely on stride, 3 chars + \r + \n = 5 stride.
        // length is 10. 10+1/5 = 2.
        assert_eq!(map.height, 2);
        assert_eq!(map.get(0, 0), Some('a'));
        assert_eq!(map.get(0, 1), Some('d'));
    }
}
