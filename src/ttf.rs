//! Writes a TrueType font. Only the tables that programs need.

use std::collections::HashMap;

/// All sizes are in units
pub struct Font {
    pub family: String,
    pub bold: bool,
    pub units_per_em: u16,
    pub ascent: i16,
    pub descent: i16,
    /// (character, number of the glyph), sorted
    pub characters: Vec<(u16, u16)>,
    /// The first one is for characters that the font does not have
    pub glyphs: Vec<Glyph>,
    /// (character, character, distance)
    pub kerning: Vec<(u16, u16, i16)>,
}

#[derive(Default)]
pub struct Glyph {
    pub advance: u16,
    /// x, y, and false for the control point of a curve
    pub contours: Vec<Vec<(i16, i16, bool)>>,
}

impl Glyph {
    /// Smallest x and y, largest x and y
    fn bounds(&self) -> [i16; 4] {
        let points = || self.contours.iter().flatten();
        let (x, y) = (|| points().map(|p| p.0), || points().map(|p| p.1));
        [x().min(), y().min(), x().max(), y().max()].map(Option::unwrap_or_default)
    }

    fn write(&self) -> Vec<u8> {
        let mut data = Vec::new();
        if self.contours.is_empty() {
            return data;
        }
        u16s(&mut data, &[self.contours.len() as u16]);
        i16s(&mut data, &self.bounds());
        let mut end = 0;
        for contour in &self.contours {
            end += contour.len();
            u16s(&mut data, &[end as u16 - 1]);
        }
        u16s(&mut data, &[0]); // no instructions
        let (mut flags, mut xs, mut ys) = (Vec::new(), Vec::new(), Vec::new());
        let (mut x, mut y) = (0, 0);
        for &(new_x, new_y, on) in self.contours.iter().flatten() {
            flags.push(on as u8 | coordinate(&mut xs, new_x as i32 - x, 1) | coordinate(&mut ys, new_y as i32 - y, 2));
            (x, y) = (new_x as i32, new_y as i32);
        }
        data.extend([flags, xs, ys].concat());
        data.resize(data.len().next_multiple_of(4), 0);
        data
    }
}

/// Adds the step to the next point in the shortest form, and returns its flags
fn coordinate(data: &mut Vec<u8>, step: i32, shift: u8) -> u8 {
    let (short, same_or_positive) = (1 << shift, 8 << shift);
    match step {
        0 => same_or_positive,
        1..=255 => {
            data.push(step as u8);
            short | same_or_positive
        }
        -255..=-1 => {
            data.push(-step as u8);
            short
        }
        _ => {
            data.extend((step as i16).to_be_bytes());
            0
        }
    }
}

fn u16s(data: &mut Vec<u8>, values: &[u16]) {
    values.iter().for_each(|v| data.extend(v.to_be_bytes()));
}

fn i16s(data: &mut Vec<u8>, values: &[i16]) {
    values.iter().for_each(|v| data.extend(v.to_be_bytes()));
}

fn u32s(data: &mut Vec<u8>, values: &[u32]) {
    values.iter().for_each(|v| data.extend(v.to_be_bytes()));
}

impl Font {
    pub fn write(&self) -> Result<Vec<u8>, String> {
        let (mut glyf, mut loca, mut hmtx) = (Vec::new(), Vec::new(), Vec::new());
        for glyph in &self.glyphs {
            u32s(&mut loca, &[glyf.len() as u32]);
            glyf.extend(glyph.write());
            u16s(&mut hmtx, &[glyph.advance]);
            i16s(&mut hmtx, &[glyph.bounds()[0]]);
        }
        u32s(&mut loca, &[glyf.len() as u32]);
        // sorted by name
        let mut tables = vec![(b"OS/2", self.os2()), (b"cmap", self.cmap()?), (b"glyf", glyf), (b"head", self.head()), (b"hhea", self.hhea()), (b"hmtx", hmtx)];
        tables.extend(self.kern().map(|kern| (b"kern", kern)));
        tables.extend([(b"loca", loca), (b"maxp", self.maxp()), (b"name", self.name()), (b"post", post())]);
        Ok(file(&tables))
    }

    /// Smallest x and y, largest x and y of all glyphs
    fn bounds(&self) -> [i16; 4] {
        let all = self.glyphs.iter().filter(|g| !g.contours.is_empty()).map(Glyph::bounds);
        all.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap_or_default()
    }

    fn head(&self) -> Vec<u8> {
        let mut data = Vec::new();
        // version, revision, checksum (later), magic number
        u32s(&mut data, &[0x10000, 0x10000, 0, 0x5F0F3CF5]);
        u16s(&mut data, &[0b11, self.units_per_em]);
        data.extend([0; 16]); // no dates, thus the same game gives the same file
        i16s(&mut data, &self.bounds());
        // style, smallest size, direction, long loca, glyph format
        u16s(&mut data, &[self.bold as u16, 8, 2, 1, 0]);
        data
    }

    fn hhea(&self) -> Vec<u8> {
        let glyphs = || self.glyphs.iter().filter(|g| !g.contours.is_empty()).map(|g| (g.advance as i32, g.bounds()));
        let right = glyphs().map(|(advance, b)| advance - b[2] as i32).min().unwrap_or(0);
        let [left, _, largest, _] = self.bounds();
        let mut data = Vec::new();
        u32s(&mut data, &[0x10000]);
        i16s(&mut data, &[self.ascent, -self.descent, 0]);
        u16s(&mut data, &[self.glyphs.iter().map(|g| g.advance).max().unwrap_or(0)]);
        i16s(&mut data, &[left, right as i16, largest, 1, 0, 0, 0, 0, 0, 0, 0]);
        u16s(&mut data, &[self.glyphs.len() as u16]);
        data
    }

    fn maxp(&self) -> Vec<u8> {
        let points = self.glyphs.iter().map(|g| g.contours.iter().map(Vec::len).sum::<usize>()).max().unwrap_or(0);
        let contours = self.glyphs.iter().map(|g| g.contours.len()).max().unwrap_or(0);
        let mut data = Vec::new();
        u32s(&mut data, &[0x10000]);
        u16s(&mut data, &[self.glyphs.len() as u16, points as u16, contours as u16, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
        data
    }

    /// Format 4: groups of characters whose glyphs also have consecutive numbers
    fn cmap(&self) -> Result<Vec<u8>, String> {
        let mut groups: Vec<(u16, u16, u16)> = Vec::new(); // first character, last character, glyph - character
        for &(character, glyph) in self.characters.iter().filter(|c| c.0 != 0xFFFF) {
            let delta = glyph.wrapping_sub(character);
            match groups.last_mut() {
                Some(group) if group.1 + 1 == character && group.2 == delta => group.1 = character,
                _ => groups.push((character, character, delta)),
            }
        }
        groups.push((0xFFFF, 0xFFFF, 1)); // the format needs this end
        let count = groups.len() as u16;
        let length = u16::try_from(16 + 8 * groups.len()).map_err(|_| "the font has too many groups of characters")?;
        let power = 1 << count.ilog2();
        let mut data = Vec::new();
        u16s(&mut data, &[0, 1, 3, 1]); // one table, for Unicode
        u32s(&mut data, &[12]);
        u16s(&mut data, &[4, length, 0, 2 * count, 2 * power, count.ilog2() as u16, 2 * (count - power)]);
        groups.iter().for_each(|g| u16s(&mut data, &[g.1]));
        u16s(&mut data, &[0]);
        groups.iter().for_each(|g| u16s(&mut data, &[g.0]));
        groups.iter().for_each(|g| u16s(&mut data, &[g.2]));
        groups.iter().for_each(|_| u16s(&mut data, &[0]));
        Ok(data)
    }

    fn kern(&self) -> Option<Vec<u8>> {
        let glyphs: HashMap<u16, u16> = self.characters.iter().copied().collect();
        let mut pairs: Vec<(u16, u16, i16)> = self.kerning.iter().filter(|k| k.2 != 0).filter_map(|k| Some((*glyphs.get(&k.0)?, *glyphs.get(&k.1)?, k.2))).collect();
        pairs.sort();
        pairs.dedup_by_key(|p| (p.0, p.1));
        pairs.truncate((0xFFFF - 14) / 6); // the length has 16 bits
        let count = pairs.len() as u16;
        let power = 1u16 << count.checked_ilog2()?;
        let mut data = Vec::new();
        u16s(&mut data, &[0, 1, 0, 14 + 6 * count, 1, count, 6 * power, power.ilog2() as u16, 6 * (count - power)]);
        for (left, right, distance) in pairs {
            u16s(&mut data, &[left, right]);
            i16s(&mut data, &[distance]);
        }
        Some(data)
    }

    fn name(&self) -> Vec<u8> {
        let style = if self.bold { "Bold" } else { "Regular" };
        let full = if self.bold { format!("{} Bold", self.family) } else { self.family.clone() };
        let postscript: String = format!("{}-{style}", self.family).chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
        let names = [(1, self.family.as_str()), (2, style), (3, &full), (4, &full), (5, "Version 1.0"), (6, &postscript)];
        let (mut data, mut text) = (Vec::new(), Vec::new());
        u16s(&mut data, &[0, names.len() as u16, 6 + 12 * names.len() as u16]);
        for (id, name) in names {
            let start = text.len();
            u16s(&mut text, &name.encode_utf16().collect::<Vec<_>>());
            u16s(&mut data, &[3, 1, 0x409, id, (text.len() - start) as u16, start as u16]);
        }
        data.extend(text);
        data
    }

    fn os2(&self) -> Vec<u8> {
        let em = self.units_per_em as i16;
        let used: Vec<i32> = self.glyphs.iter().map(|g| g.advance as i32).filter(|&a| a > 0).collect();
        let average = used.iter().sum::<i32>() / used.len().max(1) as i32;
        // the height of a letter without a round top
        let height = |character: char| {
            let glyph = self.characters.iter().find(|c| c.0 == character as u16).map(|c| &self.glyphs[c.1 as usize]);
            glyph.map_or(0, |g| g.bounds()[3])
        };
        let mut data = Vec::new();
        u16s(&mut data, &[4]);
        i16s(&mut data, &[average as i16]);
        u16s(&mut data, &[if self.bold { 700 } else { 400 }, 5, 0]); // weight, width, no limits for embedding
        // sizes of subscript, superscript, and the line through the text
        i16s(&mut data, &[em / 2, em / 2, 0, em / 8, em / 2, em / 2, 0, em / 3, em / 20, em / 4, 0]);
        data.extend([0; 10 + 16]); // panose, unicode ranges
        data.extend(b"NONE");
        let (first, last) = (self.characters.first().map_or(0, |c| c.0), self.characters.last().map_or(0, |c| c.0));
        u16s(&mut data, &[if self.bold { 1 << 5 } else { 1 << 6 }, first, last]);
        i16s(&mut data, &[self.ascent, -self.descent, 0, self.ascent, self.descent]);
        u32s(&mut data, &[1, 0]); // code page: Latin
        i16s(&mut data, &[height('x'), height('H')]);
        u16s(&mut data, &[0, 32, 2]);
        data
    }
}

fn post() -> Vec<u8> {
    let mut data = Vec::new();
    u32s(&mut data, &[0x30000, 0]); // no names of glyphs, not italic
    i16s(&mut data, &[-200, 100]); // underline
    data.extend([0; 20]);
    data
}

fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0, |sum, c| sum.wrapping_add(c.iter().enumerate().map(|(i, &b)| (b as u32) << (24 - 8 * i)).sum()))
}

fn file(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let count = tables.len() as u16;
    let power = 1 << count.ilog2();
    let mut data = Vec::new();
    u32s(&mut data, &[0x10000]);
    u16s(&mut data, &[count, 16 * power, count.ilog2() as u16, 16 * (count - power)]);
    let (mut offset, mut head) = (12 + 16 * tables.len(), 0);
    for (name, table) in tables {
        if *name == b"head" {
            head = offset;
        }
        data.extend(*name);
        u32s(&mut data, &[checksum(table), offset as u32, table.len() as u32]);
        offset += table.len().next_multiple_of(4);
    }
    for (_, table) in tables {
        data.extend(table);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let sum = 0xB1B0AFBAu32.wrapping_sub(checksum(&data));
    data[head + 8..head + 12].copy_from_slice(&sum.to_be_bytes());
    data
}
