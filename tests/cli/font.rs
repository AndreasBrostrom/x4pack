//! font, with a small font that has the format of the game

use crate::{folder, s, write, x4pack};
use std::fs;
use std::path::Path;

const FONTS: &str = "assets/fx/gui/fonts/textures";

/// The letter A is a square of 16 x 16 pixels on the line. B has no own letter. The font has 24 points, thus 32 pixels for each em.
fn write_font(root: &Path, name: &str) {
    let mut abc: Vec<u8> = Vec::new();
    let numbers = |abc: &mut Vec<u8>, numbers: &[u32]| numbers.iter().for_each(|n| abc.extend(n.to_le_bytes()));
    let shorts = |abc: &mut Vec<u8>, numbers: &[i16]| numbers.iter().for_each(|n| abc.extend(n.to_le_bytes()));
    numbers(&mut abc, &[9, 32f32.to_bits(), 0, 0, 32f32.to_bits(), 24, 8, 0, 0, 128, 64]);
    shorts(&mut abc, &[66]); // the last character
    (0..=66).for_each(|c| shorts(&mut abc, &[match c { 32 => 1, 65 => 2, 66 => 3, _ => 0 }]));
    numbers(&mut abc, &[4]);
    for (left, width, offset, advance) in [(8, 10, 1, 12), (30, 4, 0, 8), (50, 20, 2, 24), (90, 10, 1, 12)] {
        let area = [left as f32 / 128.0, 8.0 / 64.0, (left + width) as f32 / 128.0, 40.0 / 64.0];
        numbers(&mut abc, &area.map(f32::to_bits));
        shorts(&mut abc, &[offset, width, advance, 0]);
    }
    numbers(&mut abc, &[1]);
    shorts(&mut abc, &[65, 65, -2]); // kerning

    let mut dds = vec![0; 128];
    dds[..4].copy_from_slice(b"DDS ");
    (dds[12], dds[16], dds[88]) = (64, 128, 8);
    for y in 0..64 {
        for x in 0..128 {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let square = |left: f32, top: f32, right: f32, bottom: f32| (left - x).max(x - right).max(top - y).max(y - bottom);
            let distance = square(52.0, 16.0, 68.0, 32.0).min(square(10.0, 16.0, 16.0, 32.0)).min(square(92.0, 16.0, 98.0, 32.0));
            dds.push((distance * 14.0 + 127.5).round().clamp(0.0, 255.0) as u8);
        }
    }
    write(root, &format!("{FONTS}/{name}.abc"), "");
    fs::write(root.join(FONTS).join(format!("{name}.abc")), abc).unwrap();
    fs::write(root.join(FONTS).join(format!("{name}.dds")), dds).unwrap();
}

fn number(data: &[u8], at: usize) -> usize {
    u16::from_be_bytes([data[at], data[at + 1]]) as usize
}

fn table<'a>(font: &'a [u8], name: &[u8; 4]) -> &'a [u8] {
    let long = |at: usize| number(font, at) << 16 | number(font, at + 2);
    let record = (0..number(font, 4)).map(|i| 12 + 16 * i).find(|&at| &font[at..at + 4] == name).unwrap();
    &font[long(record + 8)..][..long(record + 12)]
}

#[test]
fn font() {
    let root = folder("font");
    let (source, cat, out) = (root.join("in"), root.join("01.cat"), root.join("out"));
    write_font(&source, "Test_24");
    write_font(&source, "Test Bold_24");
    write(&source, &format!("{FONTS}/old_8.abc"), "");
    write(&source, &format!("{FONTS}/old_8.gz"), "");
    x4pack(&["pack", s(&source), s(&cat)]).unwrap();

    let text = x4pack(&["font", s(&cat), s(&out)]).unwrap();
    assert!(text.contains("X4 Test.ttf: 2 characters") && text.contains("X4 Test Bold.ttf") && text.contains("X4 old: skipped"), "{text}");
    let font = fs::read(out.join("X4 Test.ttf")).unwrap();
    let sum = font.chunks(4).fold(0u32, |sum, c| sum.wrapping_add(u32::from_be_bytes(c.try_into().unwrap())));
    assert_eq!(sum, 0xB1B0AFBA);
    assert_eq!(number(table(&font, b"maxp"), 4), 4);
    // 1 pixel has 2048 / 32 units
    assert_eq!(number(table(&font, b"hmtx"), 8), 24 * 64);
    let (loca, glyf) = (table(&font, b"loca"), table(&font, b"glyf"));
    let glyph = &glyf[number(loca, 8) << 16 | number(loca, 10)..];
    let bounds: Vec<i16> = (1..5).map(|i| number(glyph, 2 * i) as i16).collect();
    // the steps of the texture move an edge by up to 0.04 pixels
    let is_right = bounds.iter().zip([4 * 64, 0, 20 * 64, 16 * 64]).all(|(&a, b)| (a - b).abs() <= 3);
    assert!(number(glyph, 0) == 1 && is_right, "{bounds:?}");
    // B is a copy of the letter for missing characters, thus only the space and A are there
    let cmap = &table(&font, b"cmap")[12..];
    assert_eq!((number(cmap, 6) / 2, number(cmap, 14), number(cmap, 16)), (3, 32, 65));
    assert_eq!(number(table(&font, b"kern"), 22) as i16, -2 * 64);

    assert!(x4pack(&["font", s(&cat), s(&out)]).unwrap_err().contains("--force"));
    let only = x4pack(&["font", s(&cat), s(&out), "--force", "--file", &format!("{FONTS}/Test_24.abc")]).unwrap();
    assert_eq!(only.lines().count(), 1, "{only}");
    assert!(x4pack(&["font", s(&cat), s(&out), "--only", "*.xml"]).unwrap_err().contains("no fonts"));
}
