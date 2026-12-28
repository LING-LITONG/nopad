//! Exercise the real Linux shaper with a private font database. No installed CJK font required.
#![cfg(target_os = "linux")]

use cosmic_text::{Attrs, AttrsList, Family, FontSystem, ShapeLine, Shaping, fontdb};
use std::path::Path;

// A minimal SFNT for shaping only. Format 12 maps one scalar to glyph 1.
fn add_face(db: &mut fontdb::Database, dir: &Path, name: &str, ch: char) -> fontdb::ID {
    let code = u32::from(ch);
    let cmap: Vec<_> = [1u32, 0x3000a, 12, 12 << 16, 28, 0, 1, code, code, 1]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
    let mut head = vec![0; 54];
    head[18..20].copy_from_slice(&1000u16.to_be_bytes());
    let mut hhea = vec![0; 36];
    hhea[34..36].copy_from_slice(&1u16.to_be_bytes());
    let tables = [
        (b"cmap", cmap),
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", vec![3, 232, 0, 0, 0, 0]),
        (b"maxp", vec![0, 0, 80, 0, 0, 2]),
    ];
    let mut data = vec![0; 12 + tables.len() * 16];
    data[1] = 1;
    data[5] = tables.len() as u8;
    for (i, (tag, table)) in tables.into_iter().enumerate() {
        let start = 12 + i * 16;
        let offset = data.len() as u32;
        data[start..start + 4].copy_from_slice(tag);
        data[start + 8..start + 12].copy_from_slice(&offset.to_be_bytes());
        data[start + 12..start + 16].copy_from_slice(&(table.len() as u32).to_be_bytes());
        data.extend(table);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let path = dir.join(format!("{name}.ttf"));
    std::fs::write(&path, data).unwrap();
    db.push_face_info(fontdb::FaceInfo {
        id: fontdb::ID::dummy(),
        source: fontdb::Source::File(path),
        index: 0,
        families: vec![(name.to_owned(), fontdb::Language::English_UnitedStates)],
        post_script_name: name.to_owned(),
        style: fontdb::Style::Normal,
        weight: fontdb::Weight::NORMAL,
        stretch: fontdb::Stretch::Normal,
        monospaced: false,
    })
}

fn glyphs(fonts: &mut FontSystem, text: &str) -> Vec<(fontdb::ID, u16)> {
    let attrs = AttrsList::new(&Attrs::new().family(Family::Name("Primary")));
    ShapeLine::new(fonts, text, &attrs, Shaping::Advanced, 4)
        .spans
        .into_iter()
        .flat_map(|s| s.words)
        .flat_map(|w| w.glyphs)
        .map(|g| (g.font_id, g.glyph_id))
        .collect()
}

#[test]
fn fullwidth_comma_uses_first_covering_face_without_pinning_misses() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = fontdb::Database::new();
    let primary = add_face(&mut db, dir.path(), "Primary", '1');
    // ShapeLine always prepares an ellipsis, even for an untruncated line.
    add_face(&mut db, dir.path(), "Ellipsis", '…');
    let miss = add_face(&mut db, dir.path(), "Miss", '文');
    let chosen = add_face(&mut db, dir.path(), "First", '，');
    add_face(&mut db, dir.path(), "Second", '，');
    let mut fonts = FontSystem::new_with_locale_and_db("zh-CN".into(), db);
    for _ in 0..2 {
        assert_eq!(glyphs(&mut fonts, "1，"), [(primary, 1), (chosen, 1)]);
        assert!(
            matches!(
                fonts.db().face(miss).unwrap().source,
                fontdb::Source::File(_)
            ),
            "a font without the comma stayed mapped"
        );
    }
    assert_eq!(glyphs(&mut fonts, "文"), [(miss, 1)]);
}

#[test]
fn missing_punctuation_still_uses_notdef_and_new_fonts_are_seen() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = fontdb::Database::new();
    let primary = add_face(&mut db, dir.path(), "Primary", '1');
    // ShapeLine always prepares an ellipsis, even for an untruncated line.
    add_face(&mut db, dir.path(), "Ellipsis", '…');
    add_face(&mut db, dir.path(), "Missing", 'x');
    let mut fonts = FontSystem::new_with_locale_and_db("zh-CN".into(), db);
    assert_eq!(glyphs(&mut fonts, "，"), [(primary, 0)]);
    let new = add_face(fonts.db_mut(), dir.path(), "Added", '，');
    assert_eq!(glyphs(&mut fonts, "，"), [(new, 1)]);
}

#[test]
fn punctuation_coverage_is_per_character_and_variation_sequences_use_full_shaping() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = fontdb::Database::new();
    add_face(&mut db, dir.path(), "Primary", '1');
    add_face(&mut db, dir.path(), "Ellipsis", '…');
    let miss = add_face(&mut db, dir.path(), "Miss", '文');
    let stop = add_face(&mut db, dir.path(), "Stop", '。');
    let comma = add_face(&mut db, dir.path(), "Comma", '，');
    let mut fonts = FontSystem::new_with_locale_and_db("zh-CN".into(), db);
    assert_eq!(glyphs(&mut fonts, "，"), [(comma, 1)]);
    assert_eq!(glyphs(&mut fonts, "。"), [(stop, 1)]);
    assert!(matches!(
        fonts.db().face(miss).unwrap().source,
        fontdb::Source::File(_)
    ));
    // A variation selector requires normal fallback, even after a cached miss.
    assert_eq!(glyphs(&mut fonts, "，\u{fe00}"), [(comma, 1)]);
    assert!(matches!(
        fonts.db().face(miss).unwrap().source,
        fontdb::Source::SharedFile(..)
    ));
}
