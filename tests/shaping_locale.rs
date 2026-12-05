use std::path::PathBuf;

use cosmic_text::{fontdb, Attrs, Buffer, Family, FontSystem, Metrics, Shaping};

/// Glyph ids of `text` shaped with Noto Sans by a font system with the given locale.
fn glyph_ids(locale: &str, text: &str) -> Vec<u16> {
    let fonts_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let mut db = fontdb::Database::new();
    db.load_font_data(std::fs::read(fonts_path.join("NotoSans-Regular.ttf")).unwrap());
    let mut font_system = FontSystem::new_with_locale_and_db(locale.to_string(), db);

    let mut buffer = Buffer::new(&mut font_system, Metrics::new(16.0, 20.0));
    let mut buffer = buffer.borrow_with(&mut font_system);
    let attrs = Attrs::new().family(Family::Name("Noto Sans"));
    buffer.set_text(text, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(true);
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.glyph_id))
        .collect()
}

/// The locale reaches the shaper, so the font's `locl` feature applies: Noto Sans has
/// Serbian forms of Cyrillic letters and comma-below forms for Romanian.
#[test]
fn locale_selects_localized_forms() {
    assert_ne!(glyph_ids("sr-RS", "б"), glyph_ids("en-US", "б"));
    assert_ne!(glyph_ids("ro-RO", "şţ"), glyph_ids("en-US", "şţ"));
    assert_eq!(glyph_ids("en-GB", "бşţ"), glyph_ids("en-US", "бşţ"));
}
