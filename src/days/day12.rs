use anyhow::{Context, Result};

pub fn run(input: &str, part: u8) -> Result<()> {
    let r = match part {
        1 => part1(input),
        2 => part2(input),
        _ => anyhow::bail!("Invalid part: {}", part),
    };
    println!("{}", r?);
    Ok(())
}

fn part1(input: &str) -> Result<i64> {
    let _puzzle = parse(input)?;
    Ok(0)
}

fn part2(input: &str) -> Result<i64> {
    let _puzzle = parse(input)?;
    Ok(0)
}


/// A 3x3 shape stored as a 9-bit bitfield.
/// Bit layout: row-major, bit 0 is top-left (0,0), bit 8 is bottom-right (2,2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub index: usize,
    /// 9-bit bitfield representing the 3x3 grid
    pub bits: u16,
}

impl Shape {
    pub const WIDTH: usize = 3;
    pub const HEIGHT: usize = 3;

    /// Get the cell at (x, y). Returns false for out-of-bounds.
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= Self::WIDTH || y >= Self::HEIGHT {
            return false;
        }
        (self.bits >> (y * Self::WIDTH + x)) & 1 != 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub width: usize,
    pub height: usize,
    pub present_counts: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleInput {
    pub shapes: Vec<Shape>,
    pub regions: Vec<Region>,
}

fn parse(input: &str) -> Result<PuzzleInput> {
    let mut shapes = Vec::new();
    let mut regions = Vec::new();

    // Split into blocks by blank lines
    for block in input.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }

        let first_line = block.lines().next().unwrap_or("");

        // Check if this is a regions block (lines like "WxH: n0 n1 ...")
        // Region lines have 'x' before ':' and have numbers after ':'
        if first_line.contains('x') && first_line.contains(": ") {
            // This is a regions block - parse each line as a region
            for line in block.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                regions.push(parse_region(line)?);
            }
        } else if first_line.ends_with(':') {
            // This is a shape block - starts with "index:"
            shapes.push(parse_shape(block)?);
        } else {
            anyhow::bail!("Unknown block format: {}", first_line);
        }
    }

    // Sort shapes by index to ensure consistent ordering
    shapes.sort_by_key(|s| s.index);

    Ok(PuzzleInput { shapes, regions })
}

fn parse_shape(block: &str) -> Result<Shape> {
    let mut lines = block.lines();

    let index_line = lines.next().context("Empty shape block")?;
    let index: usize = index_line
        .trim_end_matches(':')
        .parse()
        .with_context(|| format!("Invalid shape index: {}", index_line))?;

    let mut bits: u16 = 0;
    let mut row = 0;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        if row >= Shape::HEIGHT {
            anyhow::bail!("Shape {} has more than {} rows", index, Shape::HEIGHT);
        }
        for (col, c) in line.chars().enumerate() {
            if col >= Shape::WIDTH {
                anyhow::bail!("Shape {} has more than {} columns", index, Shape::WIDTH);
            }
            if c == '#' {
                bits |= 1 << (row * Shape::WIDTH + col);
            }
        }
        row += 1;
    }

    if row == 0 {
        anyhow::bail!("Shape {} has no grid data", index);
    }

    Ok(Shape { index, bits })
}

fn parse_region(line: &str) -> Result<Region> {
    // Parse "WxH: n0 n1 n2 ..."
    let (dimensions, counts) = line
        .split_once(':')
        .with_context(|| format!("Invalid region line (no colon): {}", line))?;

    let (width_str, height_str) = dimensions
        .trim()
        .split_once('x')
        .with_context(|| format!("Invalid dimensions (no 'x'): {}", dimensions))?;

    let width: usize = width_str
        .trim()
        .parse()
        .with_context(|| format!("Invalid width: {}", width_str))?;

    let height: usize = height_str
        .trim()
        .parse()
        .with_context(|| format!("Invalid height: {}", height_str))?;

    let present_counts: Vec<usize> = counts
        .split_whitespace()
        .map(|s| s.parse().with_context(|| format!("Invalid count: {}", s)))
        .collect::<Result<Vec<_>>>()?;

    Ok(Region {
        width,
        height,
        present_counts,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";

    #[test]
    fn test_parse_shapes_count() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        assert_eq!(puzzle.shapes.len(), 6);
        Ok(())
    }

    #[test]
    fn test_parse_shapes_indices() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        // Shapes should be sorted by index
        for (i, shape) in puzzle.shapes.iter().enumerate() {
            assert_eq!(shape.index, i, "Shape at position {} has wrong index", i);
        }
        Ok(())
    }

    #[test]
    fn test_parse_shape_0() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let shape = puzzle.shapes[0];

        assert_eq!(shape.index, 0);

        // ###  -> bits 0,1,2
        // ##.  -> bits 3,4
        // ##.  -> bits 6,7
        // Expected bits: 0b_011_011_111 = 0b011011111 = 223
        assert_eq!(shape.bits, 0b_011_011_111);

        // Verify via get()
        assert!(shape.get(0, 0) && shape.get(1, 0) && shape.get(2, 0)); // ###
        assert!(shape.get(0, 1) && shape.get(1, 1) && !shape.get(2, 1)); // ##.
        assert!(shape.get(0, 2) && shape.get(1, 2) && !shape.get(2, 2)); // ##.
        Ok(())
    }

    #[test]
    fn test_parse_shape_1() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let shape = puzzle.shapes[1];

        assert_eq!(shape.index, 1);
        // ###  -> bits 0,1,2
        // ##.  -> bits 3,4
        // .##  -> bits 7,8
        // Expected bits: 0b_110_011_111 = 415
        assert_eq!(shape.bits, 0b_110_011_111);

        // Verify via get()
        assert!(shape.get(0, 0) && shape.get(1, 0) && shape.get(2, 0)); // ###
        assert!(shape.get(0, 1) && shape.get(1, 1) && !shape.get(2, 1)); // ##.
        assert!(!shape.get(0, 2) && shape.get(1, 2) && shape.get(2, 2)); // .##
        Ok(())
    }

    #[test]
    fn test_parse_shape_5() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let shape = puzzle.shapes[5];

        assert_eq!(shape.index, 5);
        // ###  -> bits 0,1,2
        // .#.  -> bit 4
        // ###  -> bits 6,7,8
        // Expected bits: 0b_111_010_111 = 471
        assert_eq!(shape.bits, 0b_111_010_111);

        // Verify via get()
        assert!(shape.get(0, 0) && shape.get(1, 0) && shape.get(2, 0)); // ###
        assert!(!shape.get(0, 1) && shape.get(1, 1) && !shape.get(2, 1)); // .#.
        assert!(shape.get(0, 2) && shape.get(1, 2) && shape.get(2, 2)); // ###
        Ok(())
    }

    #[test]
    fn test_parse_regions_count() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        assert_eq!(puzzle.regions.len(), 3);
        Ok(())
    }

    #[test]
    fn test_parse_region_0() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let region = &puzzle.regions[0];

        // 4x4: 0 0 0 0 2 0
        assert_eq!(region.width, 4);
        assert_eq!(region.height, 4);
        assert_eq!(region.present_counts, vec![0, 0, 0, 0, 2, 0]);
        Ok(())
    }

    #[test]
    fn test_parse_region_1() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let region = &puzzle.regions[1];

        // 12x5: 1 0 1 0 2 2
        assert_eq!(region.width, 12);
        assert_eq!(region.height, 5);
        assert_eq!(region.present_counts, vec![1, 0, 1, 0, 2, 2]);
        Ok(())
    }

    #[test]
    fn test_parse_region_2() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;
        let region = &puzzle.regions[2];

        // 12x5: 1 0 1 0 3 2
        assert_eq!(region.width, 12);
        assert_eq!(region.height, 5);
        assert_eq!(region.present_counts, vec![1, 0, 1, 0, 3, 2]);
        Ok(())
    }

    #[test]
    fn test_parse_full_structure() -> Result<()> {
        let puzzle = parse(TEST_INPUT)?;

        // Verify we have all shapes and regions
        assert_eq!(puzzle.shapes.len(), 6);
        assert_eq!(puzzle.regions.len(), 3);

        // All shapes are 3x3 (constants)
        assert_eq!(Shape::WIDTH, 3);
        assert_eq!(Shape::HEIGHT, 3);

        // Verify all regions have 6 present counts (one per shape)
        for region in &puzzle.regions {
            assert_eq!(
                region.present_counts.len(),
                puzzle.shapes.len(),
                "Region should have count for each shape"
            );
        }

        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }
}

