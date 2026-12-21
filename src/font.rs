//! Makes TrueType fonts from the fonts of the game

use crate::atlas::{Atlas, Letter, MARGIN, Texture};
use crate::catalog;
use crate::outline;
use crate::plan::Job;
use crate::ttf::{Font, Glyph};
use std::collections::HashMap;
use std::fs::{self, File};
use std::path::Path;

const UNITS_PER_EM: u16 = 2048;

/// Converts each .abc file of `fonts`. The textures are in `all`, because the options can leave them out of `fonts`.
/// Returns one line for each font.
pub fn run(fonts: &[Job], all: &[Job], out: &Path, force: bool) -> Result<Vec<String>, String> {
    let textures: HashMap<String, &Job> = all.iter().filter_map(|j| Some((j.path.to_lowercase().strip_suffix(".dds")?.to_string(), j))).collect();
    let (mut lines, mut written) = (Vec::new(), 0);
    for font in fonts {
        let Some(path) = font.path.to_lowercase().strip_suffix(".abc").map(str::to_string) else { continue };
        let name = Name::new(&font.path);
        let Some(texture) = textures.get(&path) else {
            lines.push(format!("{}: skipped, there is no .dds texture", name.full()));
            continue;
        };
        // the fonts of a DLC or a mod get their own folder, like with unpack --merged
        let target = out.join(&name.folder).join(format!("{}.ttf", name.full()));
        if !force && target.exists() {
            return Err(format!("{} exists already. Use --force to replace it", target.display()));
        }
        let (metrics, pixels) = (read(font)?, read(texture)?);
        let wrong = |e: String| format!("{}: {e}", font.path);
        let texture = match Texture::parse(&pixels) {
            Ok(texture) => texture,
            Err(e) => {
                lines.push(format!("{}: skipped, {e}", name.full()));
                continue;
            }
        };
        let font = convert(&Atlas::parse(&metrics).map_err(wrong)?, &texture, &name);
        let data = font.write().map_err(wrong)?;
        fs::create_dir_all(target.parent().unwrap_or(out)).and_then(|_| fs::write(&target, data)).map_err(|e| format!("{}: {e}", target.display()))?;
        written += 1;
        lines.push(format!("{}: {} characters", target.display(), font.characters.len()));
    }
    if written == 0 {
        lines.push("there are no fonts in the selected files. A font is an .abc file with a .dds texture".into());
        return Err(lines.join("\n"));
    }
    Ok(lines)
}

fn read(job: &Job) -> Result<Vec<u8>, String> {
    let dat = &job.catalog.dat;
    let mut file = File::open(dat).map_err(|e| format!("{}: {e}", dat.display()))?;
    catalog::read(&mut file, job.entry)
}

/// "extensions/x/assets/fx/gui/fonts/textures/Zekton Bold_32.abc" is the font Zekton Bold with 32 points
struct Name {
    /// "extensions/x" or ""
    folder: String,
    /// With X4, because the original font can be installed too
    family: String,
    bold: bool,
    points: Option<f32>,
}

impl Name {
    fn new(path: &str) -> Name {
        let mut parts = path.split('/');
        let folder = match (parts.next(), parts.next(), parts.next()) {
            (Some(extensions), Some(id), Some(_)) if extensions.eq_ignore_ascii_case("extensions") => format!("{extensions}/{id}"),
            _ => String::new(),
        };
        let file = path.rsplit('/').next().unwrap_or(path);
        let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        let (name, points) = match stem.rsplit_once('_').map(|(name, size)| (name, size.parse::<u16>())) {
            Some((name, Ok(points))) if points > 0 => (name, Some(points as f32)),
            _ => (stem, None),
        };
        let (family, bold) = match name.rsplit_once(' ') {
            Some((family, style)) if style.eq_ignore_ascii_case("bold") => (family, true),
            _ => (name, false),
        };
        Name { folder, family: format!("X4 {family}"), bold, points }
    }

    fn full(&self) -> String {
        format!("{}{}", self.family, if self.bold { " Bold" } else { "" })
    }
}

fn convert(atlas: &Atlas, texture: &Texture, name: &Name) -> Font {
    // Egosoft made the textures with 96 pixels for each inch, and an inch has 72 points
    let em = name.points.map_or(atlas.ascent + atlas.descent, |points| points * 96.0 / 72.0);
    let scale = UNITS_PER_EM as f32 / em;
    let units = |pixels: f32| (pixels * scale).round() as i16;
    let glyph = |letter: &Letter| {
        let mut contours = Vec::new();
        for contour in outline::outlines(&texture.field(letter)) {
            let x = |x: f32| units(x - MARGIN as f32 + letter.offset as f32);
            let y = |y: f32| units(atlas.ascent - (y - MARGIN as f32));
            let mut points: Vec<_> = contour.into_iter().map(|(p, on)| (x(p.x), y(p.y), on)).collect();
            points.dedup_by_key(|p| (p.0, p.1));
            if points.len() > 2 {
                contours.push(points);
            }
        }
        Glyph { advance: units(letter.advance.max(0) as f32) as u16, contours }
    };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let glyphs = std::thread::scope(|scope| {
        let parts: Vec<_> = atlas.letters.chunks(atlas.letters.len().div_ceil(threads)).map(|part| scope.spawn(move || part.iter().map(glyph).collect::<Vec<_>>())).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    let is_there = |&&(character, number): &&(u16, u16)| {
        let character = char::from_u32(character as u32).unwrap_or_default();
        let letter = &atlas.letters[number as usize];
        // a space can be the same as a missing character
        !character.is_control() && (character.is_whitespace() || !texture.is_missing(atlas, letter))
    };
    Font {
        family: name.family.clone(),
        bold: name.bold,
        units_per_em: UNITS_PER_EM,
        ascent: units(atlas.ascent),
        descent: units(atlas.descent),
        characters: atlas.characters.iter().filter(is_there).copied().collect(),
        glyphs,
        kerning: atlas.kerning.iter().map(|&(a, b, distance)| (a, b, units(distance as f32))).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let name = Name::new("assets/fx/gui/fonts/textures/Zekton Bold_32.abc");
        assert_eq!((name.folder.as_str(), name.full().as_str(), name.bold, name.points), ("", "X4 Zekton Bold", true, Some(32.0)));
        let name = Name::new("extensions/my_mod/assets/my_font.abc");
        assert_eq!((name.folder.as_str(), name.full().as_str(), name.bold, name.points), ("extensions/my_mod", "X4 my_font", false, None));
    }
}
