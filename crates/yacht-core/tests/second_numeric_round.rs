use std::{hint::black_box, time::Instant};
use yacht_core::{html, style::Style, table::Table};

#[test]
fn number_with_leading_vertical_tab_is_still_right_aligned() {
    let value = "\u{000b}123";
    assert_eq!(value.trim(), "123");
    assert!(html::is_numeric(value));
    let table = Table::from_parts(vec!["Quantity".into()], vec![vec![value.into()]]).unwrap();
    for mode in [html::OutputMode::Document, html::OutputMode::Table] {
        let rendered = html::output(&table, &Style::default(), None, mode, &|| false).unwrap();
        assert!(rendered.contains("<td class=\"num\""));
    }
}

#[test]
fn optimized_prefix_preserves_sign_group_and_fraction_rules() {
    for number in [
        "0",
        "-0",
        "+0042",
        "123456789012345678901",
        "9,123",
        "+9,123.50",
        "  -12.3\t",
        "\u{2003}17\u{a0}",
        "000,001.00",
    ] {
        assert!(html::is_numeric(number), "{number:?}");
    }
    for text in [
        "",
        " ",
        "+",
        "-",
        "--1",
        "12+",
        "9,1",
        "9,1234",
        "1,01,234",
        "1000,001",
        ".5",
        "-.5",
        "+1.",
        "1.2.3",
        "1.2,000",
        "123abc",
        "\u{0b}1,2",
        "²",
        "１",
    ] {
        assert!(!html::is_numeric(text), "{text:?}");
    }
}

#[test]
#[ignore = "opt-in synthetic rendering timing"]
fn render_numeric_documents() {
    for mixed in [false, true] {
        let rows = (0..14000)
            .map(|i| {
                vec![
                    format!("{i}"),
                    format!("+{}", i * 37),
                    if mixed {
                        format!("{i}.25")
                    } else {
                        format!("{}", i * 19)
                    },
                    if mixed {
                        format!("Item {i} & detail")
                    } else {
                        format!("-{}", i * 17)
                    },
                ]
            })
            .collect();
        let table =
            Table::from_parts(vec!["A".into(), "B".into(), "C".into(), "D".into()], rows).unwrap();
        let mut samples = Vec::new();
        let mut fingerprint = None;
        for _ in 0..13 {
            let start = Instant::now();
            let output = html::output(
                black_box(&table),
                &Style::default(),
                None,
                html::OutputMode::Document,
                &|| false,
            )
            .unwrap();
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
            let mut hash = 0xcbf29ce484222325u64;
            for byte in output.bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x100000001b3);
            }
            if let Some(previous) = fingerprint {
                assert_eq!(previous, hash);
            }
            fingerprint = Some(hash);
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "YACHT_NUMERIC mixed={mixed} median_ms={:.5} fnv={:016x}",
            samples[6],
            fingerprint.unwrap()
        );
    }
}

#[test]
fn numeric_classifier_matches_trimmed_grammar_for_short_tokens() {
    let grammar =
        regex::Regex::new(r"\A[+-]?(?:[0-9]+|[0-9]{1,3}(?:,[0-9]{3})+)(?:\.[0-9]+)?\z").unwrap();
    let alphabet = [
        "0", "9", "+", "-", ",", ".", "x", " ", "\t", "\u{0b}", "\u{a0}", "１",
    ];
    let mut values = vec![String::new()];
    for _ in 0..4 {
        for token in std::mem::take(&mut values) {
            assert_eq!(
                html::is_numeric(&token),
                grammar.is_match(token.trim()),
                "{token:?}"
            );
            for part in alphabet {
                values.push(token.clone() + part);
            }
        }
    }
    for token in values {
        assert_eq!(
            html::is_numeric(&token),
            grammar.is_match(token.trim()),
            "{token:?}"
        );
    }
}
