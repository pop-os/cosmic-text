use cosmic_text::{fontdb, Attrs, Buffer, Cursor, FontSystem, Metrics, Shaping};

fn layout(text: &str) -> Buffer {
    let mut font_system =
        FontSystem::new_with_locale_and_db("en-US".into(), fontdb::Database::new());
    for font in [
        "fonts/Inter-Regular.ttf",
        "fonts/NotoSansArabic.ttf",
        "fonts/NotoSansDevanagari.ttf",
    ] {
        font_system
            .db_mut()
            .load_font_data(std::fs::read(font).unwrap());
    }
    let mut buffer = Buffer::new(&mut font_system, Metrics::new(14.0, 20.0));
    buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
    buffer.shape_until_scroll(&mut font_system, false);
    buffer
}

#[test]
fn caret_goes_after_the_last_ltr_character() {
    // The vowel sign of "कि" is drawn before its consonant, so stopping at the
    // first glyph of the syllable leaves the caret in the wrong spot.
    for text in ["कि", "की", "हिन्दी"] {
        let buffer = layout(text);
        let run = buffer.layout_runs().next().unwrap();
        let syllable: Vec<_> = run.glyphs.iter().filter(|g| g.end == text.len()).collect();
        assert_eq!(
            syllable.len(),
            2,
            "{text} should end in a two glyph syllable"
        );

        let last = syllable[1];
        assert_eq!(
            run.cursor_position(&Cursor::new(0, text.len())),
            Some(last.x + last.w),
            "{text}"
        );
    }
}

#[test]
fn caret_goes_after_the_last_rtl_character() {
    let text = "وَ";
    let buffer = layout(text);
    let run = buffer.layout_runs().next().unwrap();
    assert_eq!(run.glyphs.len(), 2, "expected a letter and its vowel mark");

    let letter = run.glyphs.iter().find(|g| g.w > 0.0).unwrap();
    assert_eq!(
        run.cursor_position(&Cursor::new(0, 0)),
        Some(letter.x + letter.w)
    );
    assert_eq!(
        run.cursor_position(&Cursor::new(0, text.len())),
        Some(letter.x)
    );
}

#[test]
fn caret_is_visible_after_rtl_text_in_an_ltr_line() {
    let text = "ab آب";
    let buffer = layout(text);
    let run = buffer.layout_runs().next().unwrap();
    let last = run.glyphs.iter().find(|g| g.end == text.len()).unwrap();
    assert_eq!(
        run.cursor_position(&Cursor::new(0, text.len())),
        Some(last.x)
    );
}
