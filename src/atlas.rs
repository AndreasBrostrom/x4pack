//! Reads the fonts of the game. A font is an .abc file with the position and the width of each letter, and a .dds texture with all letters.
//!
//! The .abc format, little endian:
//!   u32 version (8 or 9), f32 height, f32 space above, f32 space below, f32 distance between lines
//!   i32 ascent, i32 descent, i32 external leading, i32 zero, u32 texture width, u32 texture height
//!   u16 last character, then one u16 for each character from 0 to the last: the number of its letter, 0 if there is none
//!   u32 count, then for each letter: f32 left, top, right, bottom (0 to 1), i16 offset, i16 width, i16 advance, i16 zero
//!   only version 9: u32 count, then for each kerning pair: u16 character, u16 character, i16 distance
//!
//! The texture has one byte for each pixel: the distance to the edge of the letter. The shader ui_unlit_sdf puts the edge at 0.5, less is inside.

/// All sizes are in pixels of the texture
#[derive(Debug)]
pub struct Atlas {
    pub ascent: f32,
    pub descent: f32,
    /// (character, number of the letter), sorted
    pub characters: Vec<(u16, u16)>,
    /// The first one is for characters that the font does not have
    pub letters: Vec<Letter>,
    /// (character, character, distance)
    pub kerning: Vec<(u16, u16, i16)>,
}

#[derive(Debug)]
pub struct Letter {
    /// left, top, right, bottom, from 0 to 1
    area: [f32; 4],
    /// from the pen to the left side of the area
    pub offset: i16,
    /// from the pen to the next letter
    pub advance: i16,
}

pub struct Texture<'a> {
    width: usize,
    height: usize,
    pixels: &'a [u8],
}

/// The distances around one letter. Less than 0 is inside.
pub struct Field {
    pub width: usize,
    pub height: usize,
    pub values: Vec<f32>,
}

/// Letters can be a little larger than their area. The next letter is at least 9 pixels away.
pub const MARGIN: usize = 3;

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (first, rest) = self.0.split_first_chunk().ok_or("the .abc file is too short")?;
        self.0 = rest;
        Ok(*first)
    }

    fn u16(&mut self) -> Result<u16, String> {
        self.bytes().map(u16::from_le_bytes)
    }

    fn i16(&mut self) -> Result<i16, String> {
        self.bytes().map(i16::from_le_bytes)
    }

    fn u32(&mut self) -> Result<u32, String> {
        self.bytes().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Result<f32, String> {
        self.bytes().map(f32::from_le_bytes)
    }
}

impl Atlas {
    pub fn parse(data: &[u8]) -> Result<Atlas, String> {
        let mut data = Reader(data);
        let version = data.u32()?;
        if ![8, 9].contains(&version) {
            return Err(format!("version {version} of the .abc format is unknown"));
        }
        data.bytes::<4>()?; // height
        let above = data.f32()?;
        data.bytes::<8>()?; // space below, distance between lines
        let (ascent, descent) = (data.u32()? as i32, data.u32()? as i32);
        data.bytes::<16>()?; // leading, zero, size of the texture
        let last = data.u16()?;
        let mut characters = Vec::new();
        for character in 0..=last {
            match data.u16()? {
                0 => {}
                number => characters.push((character, number)),
            }
        }
        let mut letters = Vec::new();
        for _ in 0..data.u32()? {
            let area = [data.f32()?, data.f32()?, data.f32()?, data.f32()?];
            let (offset, _width, advance, _zero) = (data.i16()?, data.i16()?, data.i16()?, data.i16()?);
            letters.push(Letter { area, offset, advance });
        }
        if letters.is_empty() || letters.len() > 0xFFFF || characters.iter().any(|&(_, number)| number as usize >= letters.len()) {
            return Err("the numbers of the letters in the .abc file are wrong".into());
        }
        let mut kerning = Vec::new();
        if version >= 9 {
            for _ in 0..data.u32()? {
                kerning.push((data.u16()?, data.u16()?, data.i16()?));
            }
        }
        Ok(Atlas { ascent: ascent as f32 + above, descent: descent as f32, characters, letters, kerning })
    }
}

impl Texture<'_> {
    /// Only the format of the fonts: one byte for each pixel, not compressed
    pub fn parse(data: &[u8]) -> Result<Texture<'_>, String> {
        let number = |at: usize| data.get(at..at + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
        let (height, width, four_cc, bits) = (number(12), number(16), number(84), number(88));
        if !data.starts_with(b"DDS ") || four_cc != 0 || bits != 8 {
            return Err("the texture does not contain distances".into());
        }
        let size = width.checked_mul(height).ok_or("the texture is too large")?;
        let pixels = data[128.min(data.len())..].get(..size).ok_or("the texture is too short")?;
        Ok(Texture { width, height, pixels })
    }

    /// The fonts of the game use copies of the first letter for characters that they do not have
    pub fn is_missing(&self, atlas: &Atlas, letter: &Letter) -> bool {
        let first = &atlas.letters[0];
        (letter.offset, letter.advance) == (first.offset, first.advance) && self.rows(letter).eq(self.rows(first))
    }

    /// left, top, right, bottom in pixels
    fn area(&self, letter: &Letter) -> [usize; 4] {
        let pixel = |part: f32, size: usize| (part.clamp(0.0, 1.0) * size as f32).round() as usize;
        let [left, top, right, bottom] = letter.area;
        let (left, top) = (pixel(left, self.width), pixel(top, self.height));
        [left, top, pixel(right, self.width).max(left), pixel(bottom, self.height).max(top)]
    }

    fn rows(&self, letter: &Letter) -> impl Iterator<Item = &[u8]> {
        let [left, top, right, bottom] = self.area(letter);
        (top..bottom).map(move |y| &self.pixels[y * self.width + left..y * self.width + right])
    }

    /// The area of the letter and MARGIN pixels on each side
    pub fn field(&self, letter: &Letter) -> Field {
        let [left, top, right, bottom] = self.area(letter);
        let (width, height) = (right - left + 2 * MARGIN, bottom - top + 2 * MARGIN);
        let mut values = vec![127.5; width * height];
        // the border stays outside, thus all outlines are closed
        for y in 1..height - 1 {
            for x in 1..width - 1 {
                let (x_all, y_all) = (left + x, top + y);
                if (MARGIN..self.width + MARGIN).contains(&x_all) && (MARGIN..self.height + MARGIN).contains(&y_all) {
                    values[y * width + x] = self.pixels[(y_all - MARGIN) * self.width + x_all - MARGIN] as f32 - 127.5;
                }
            }
        }
        Field { width, height, values }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_files() {
        assert!(Atlas::parse(b"").unwrap_err().contains("too short"));
        assert!(Atlas::parse(&[7, 0, 0, 0]).unwrap_err().contains("version 7"));
        let mut data = vec![0; 0x2c];
        data[0] = 8;
        data.extend([0, 0, 5, 0, 1, 0, 0, 0]); // character 0 is letter 5, but there is only one letter
        data.extend([0; 24]);
        assert!(Atlas::parse(&data).unwrap_err().contains("numbers"));
        assert!(Texture::parse(b"DDS").is_err());
        let mut data = vec![0; 128];
        data[..4].copy_from_slice(b"DDS ");
        (data[12], data[16], data[88]) = (2, 2, 8);
        assert!(Texture::parse(&data).is_err_and(|e| e.contains("too short")));
        data.extend([0; 4]);
        assert!(Texture::parse(&data).is_ok());
        data[84..88].copy_from_slice(b"DXT5");
        assert!(Texture::parse(&data).is_err());
    }
}
