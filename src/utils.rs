use std::collections::HashMap;

pub trait Map {
    fn get(&self, x: i32, y: i32) -> Option<char>;
    fn width(&self) -> usize;
    fn height(&self) -> usize;
}

#[derive(Debug, Clone)]
pub struct CharMap<'a> {
    data: &'a str,
    pub width: usize,
    pub height: usize,
    stride: usize,
}

impl<'a> Map for CharMap<'a> {
    fn get(&self, x: i32, y: i32) -> Option<char> {
        self.get(x, y)
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }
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

    pub fn find(&self, target: char) -> Option<(i32, i32)> {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x as i32, y as i32) == Some(target) {
                    return Some((x as i32, y as i32));
                }
            }
        }
        None
    }

    pub fn to_mutable(&self) -> MutableCharMap {
        MutableCharMap {
            data: self.data.as_bytes().to_vec(),
            width: self.width,
            height: self.height,
            stride: self.stride,
        }
    }
}

pub struct MutableCharMap {
    data: Vec<u8>,
    pub width: usize,
    pub height: usize,
    stride: usize,
}

impl Map for MutableCharMap {
    fn get(&self, x: i32, y: i32) -> Option<char> {
        self.get(x, y)
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.height
    }
}

impl MutableCharMap {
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
        Some(self.data[index] as char)
    }

    pub fn set(&mut self, x: i32, y: i32, c: char) {
        if x < 0 || y < 0 {
            return;
        }
        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return;
        }

        let index = y * self.stride + x;
        self.data[index] = c as u8;
    }

    pub fn find(&self, target: char) -> Option<(i32, i32)> {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.get(x as i32, y as i32) == Some(target) {
                    return Some((x as i32, y as i32));
                }
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
pub struct VirtualMap<T> {
    data: HashMap<(i64, i64), T>,
    default: T,
    dimensions: Option<(i64, i64)>,
}

impl<T> VirtualMap<T> {
    pub fn new(default: T, dimensions: Option<(i64, i64)>) -> Self {
        Self {
            data: HashMap::new(),
            default,
            dimensions,
        }
    }

    pub fn get(&self, x: i64, y: i64) -> Option<&T> {
        // If dimensions are set, check bounds
        if let Some((width, height)) = self.dimensions {
            if x < 0 || y < 0 || x >= width || y >= height {
                return None;
            }
        }

        // Return the stored value or the default
        Some(self.data.get(&(x, y)).unwrap_or(&self.default))
    }

    pub fn set(&mut self, x: i64, y: i64, value: T) {
        self.data.insert((x, y), value);
    }
}

impl<T: std::fmt::Display> VirtualMap<T> {
    pub fn print(&self) {
        if self.data.is_empty() {
            println!("(empty map)");
            return;
        }

        let min_x = self.data.keys().map(|(x, _)| *x).min().unwrap();
        let max_x = self.data.keys().map(|(x, _)| *x).max().unwrap();
        let min_y = self.data.keys().map(|(_, y)| *y).min().unwrap();
        let max_y = self.data.keys().map(|(_, y)| *y).max().unwrap();

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let cell = self.data.get(&(x, y)).unwrap_or(&self.default);
                print!("{}", cell);
            }
            println!();
        }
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

    #[test]
    fn test_mutable_map() {
        let input = "abc\ndef";
        let map = CharMap::new(input);
        let mut mut_map = map.to_mutable();

        assert_eq!(mut_map.get(0, 0), Some('a'));
        mut_map.set(0, 0, 'z');
        assert_eq!(mut_map.get(0, 0), Some('z'));

        // Original shouldn't change
        assert_eq!(map.get(0, 0), Some('a'));
    }

    #[test]
    fn test_trait_usage() {
        fn get_corner(map: &impl Map) -> Option<char> {
            map.get(0, 0)
        }

        let input = "abc";
        let map = CharMap::new(input);
        assert_eq!(get_corner(&map), Some('a'));

        let mut_map = map.to_mutable();
        assert_eq!(get_corner(&mut_map), Some('a'));
    }
}
