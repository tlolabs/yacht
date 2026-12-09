use yacht_core::{
    csv::{self, Delimiter},
    html, preview,
    style::Style,
};

#[test]
fn dark_hsl_fills_select_the_same_readable_text_as_their_rgb_equivalent() {
    assert_eq!(html::accessible_text_color("hsl(0, 0%, 0%)"), "#ffffff");
    assert_eq!(html::accessible_text_color("hsl(0 0% 0% / 0)"), "#222222");
    assert_eq!(
        html::accessible_text_color("hsla(0, 0%, 0%, 10%)"),
        "#222222"
    );
    assert_eq!(html::accessible_text_color("hsl(240 100 25)"), "#ffffff");
    assert_eq!(html::accessible_text_color("hsl(0 0% 100%)"), "#222222");
    assert_eq!(html::accessible_text_color("hsl(-120 100% 25%)"), "#ffffff");
    assert_eq!(
        html::accessible_text_color("hsla(600, 100%, 25%, 1)"),
        "#ffffff"
    );
    assert_eq!(
        html::accessible_text_color("hsl(120 100% 50% / 100%)"),
        "#222222"
    );
    assert_eq!(html::accessible_text_color("hsl(240,,100%,25%)"), "#222222");
    assert_eq!(
        html::accessible_text_color("hsl(240,100%,25% / 1)"),
        "#222222"
    );
    let table = csv::parse(b"Name\nTom\n", Delimiter::Comma, &|| false).unwrap();
    let style = Style {
        body_bg: "hsl(240 100% 25%)".into(),
        ..Default::default()
    };
    let html = html::output(&table, &style, None, html::OutputMode::Document, &|| false).unwrap();
    assert!(
        html.contains("background: hsl(240 100% 25%);\n      color: #ffffff;"),
        "{html}"
    );
}

#[test]
fn qt_preview_uses_legacy_hsl_while_source_preserves_css_syntax() {
    let table = csv::parse(b"Name,Note\nTom,Sample\n", Delimiter::Comma, &|| false).unwrap();
    let style = Style {
        header_bg: "hsl(120 100 25 / 90%)".into(),
        body_bg: "hsl(-120 100% 25%)".into(),
        first_column_bg: "hsl(240, 100%, 25%, 0.8)".into(),
        first_column_enabled: true,
        ..Default::default()
    };
    let mode = html::OutputMode::Table;
    let qt = preview::generate_with_renderer(&table, &style, 200, mode, true, &|| false).unwrap();
    let export = html::output(&table, &style, None, mode, &|| false).unwrap();
    assert!(qt.html.contains("background: hsla(120, 100%, 25%, 0.9);"));
    assert!(qt
        .html
        .contains("background: hsl(240, 100%, 25%); color: #ffffff;"));
    assert!(qt
        .html
        .contains("background: hsla(240, 100%, 25%, 0.8); color: #ffffff;"));
    assert!(export.contains("background: hsl(120 100 25 / 90%);"));
    assert!(export.contains("background: hsl(-120 100% 25%); color: #ffffff;"));
    assert!(export.contains("background: hsl(240, 100%, 25%, 0.8); color: #ffffff;"));
    assert_eq!(qt.source, export);
}

#[test]
fn complete_unquoted_fields_match_streamed_fragments_and_preserve_empty_cells() {
    use std::io::Cursor;
    for delimiter in [
        Delimiter::Comma,
        Delimiter::Tab,
        Delimiter::Semicolon,
        Delimiter::Pipe,
    ] {
        let sep = char::from(delimiter.byte());
        let input = format!("Name{sep}Notes\r\nCafé{sep}plain\r\n{sep}trail{sep}\n\nTom{sep}\"line 1\r\nline 2\"\rFinal{sep}");
        let parsed = csv::parse(input.as_bytes(), delimiter, &|| false).unwrap();
        assert_eq!(
            parsed.rows,
            vec![
                vec!["Café", "plain"],
                vec!["", "trail", ""],
                vec![],
                vec!["Tom", "line 1\r\nline 2"],
                vec!["Final", ""],
            ]
        );
        for chunk_size in 1..=input.len() {
            let streamed = csv::read_stream(
                Cursor::new(input.as_bytes()),
                delimiter,
                chunk_size,
                &|| false,
            )
            .unwrap();
            assert_eq!(streamed.header, parsed.header);
            assert_eq!(streamed.rows, parsed.rows);
        }
    }
}
