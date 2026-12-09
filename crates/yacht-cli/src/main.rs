use std::{
    ffi::{OsStr, OsString},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
use yacht_core::{csv::Delimiter, files, html::OutputMode, invalid, style::Style, Result};
const HELP: &str = "YACHT — Yet Another CSV HTML Translator
Usage: yacht input.csv [more.csv ...] [options]
  -o, --output PATH       Output for one input (default: beside CSV)
  --overwrite            Explicitly allow replacing existing HTML
  --delimiter VALUE      comma, tab, semicolon, pipe (default: comma)
  --unstyled             Omit all styling
  --html-output MODE     document (default) or table (inline styles for pasting)
  --table-class TEXT      CSS classes
  --font-family TEXT      Comma-separated font names
  --font-size N           Font size in pixels
  --cell-padding N        Cell padding in pixels
  --border-width N        Border width in pixels
  --border-style STYLE    solid, dashed, dotted, double, none, ...
  --border-color COLOR    CSS color
  --header-bg COLOR       Header background
  --header-text-color COLOR
  --body-bg COLOR         Body background
  --first-column BOOL     First-column background fill
  --first-column-bg COLOR First-column background color
  --zebra BOOL            true/false, yes/no, y/n, on/off, 1/0
  --zebra-bg COLOR        Alternating row color
  --hover BOOL            Hover highlight
  --hover-bg COLOR        Hover background
  --border-collapse MODE  collapse or separate
  --border-spacing N      Border spacing in pixels
  --                     End options; remaining arguments are paths";
fn strip_ascii_prefix<'a>(text: &'a OsStr, prefix: &str) -> Option<&'a OsStr> {
    assert!(prefix.is_ascii());
    let suffix = text.as_encoded_bytes().strip_prefix(prefix.as_bytes())?;
    // SAFETY: The bytes come from this OsStr, and the cut follows an ASCII prefix.
    Some(unsafe { OsStr::from_encoded_bytes_unchecked(suffix) })
}
fn path(text: &OsStr) -> PathBuf {
    expand_path(text, || {
        std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
    })
}
fn expand_path(text: &OsStr, home: impl FnOnce() -> Option<OsString>) -> PathBuf {
    let rest = strip_ascii_prefix(text, "~/").or_else(|| {
        if cfg!(windows) {
            strip_ascii_prefix(text, r"~\")
        } else {
            None
        }
    });
    if text == "~" || rest.is_some() {
        if let Some(home) = home() {
            let home = PathBuf::from(home);
            return match rest {
                Some(rest) => home.join(rest),
                None => home,
            };
        }
    }
    PathBuf::from(text)
}
fn run(args: Vec<OsString>, cancel: &dyn Fn() -> bool) -> Result<()> {
    if args.is_empty() {
        println!("{HELP}");
        return Ok(());
    }
    let mut style = Style::default();
    let mut output_mode = OutputMode::Document;
    let (mut inputs, mut output, mut delimiter, mut overwrite, mut positional) =
        (vec![], None, Delimiter::Comma, false, false);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if positional || !arg.as_encoded_bytes().starts_with(b"-") {
            inputs.push(arg);
            continue;
        }
        if let Some(value) =
            strip_ascii_prefix(&arg, "--output=").or_else(|| strip_ascii_prefix(&arg, "-o="))
        {
            output = Some(value.to_os_string());
            continue;
        }
        let arg = arg
            .to_str()
            .ok_or_else(|| invalid("Options must use valid Unicode."))?;
        match arg {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--" => {
                positional = true;
                continue;
            }
            "--overwrite" => {
                overwrite = true;
                continue;
            }
            "--unstyled" => {
                style = Style::unstyled();
                continue;
            }
            _ => {}
        }
        let (flag, value) = if let Some((flag, value)) = arg.split_once('=') {
            (flag, OsString::from(value))
        } else {
            let value = args
                .next()
                .ok_or_else(|| invalid(format!("Missing value for {arg}.")))?;
            (arg, value)
        };
        if flag == "-o" || flag == "--output" {
            output = Some(value);
            continue;
        }
        let value = value
            .into_string()
            .map_err(|_| invalid(format!("{flag} requires a valid Unicode value.")))?;
        if flag == "--overwrite" {
            overwrite = match value.to_lowercase().as_str() {
                "1" | "true" | "yes" | "y" | "on" => true,
                "0" | "false" | "no" | "n" | "off" => false,
                _ => return Err(invalid(format!("Invalid boolean: {value}"))),
            };
            continue;
        }
        if flag == "--unstyled" {
            let unstyled = match value.to_lowercase().as_str() {
                "1" | "true" | "yes" | "y" | "on" => true,
                "0" | "false" | "no" | "n" | "off" => false,
                _ => return Err(invalid(format!("Invalid boolean: {value}"))),
            };
            if unstyled {
                style = Style::unstyled();
            }
            continue;
        }
        if flag == "--delimiter" {
            delimiter = match value.as_str() {
                "comma" => Delimiter::Comma,
                "tab" => Delimiter::Tab,
                "semicolon" => Delimiter::Semicolon,
                "pipe" => Delimiter::Pipe,
                _ => return Err(invalid(format!("Unknown delimiter: {value}"))),
            };
            continue;
        }
        if flag == "--html-output" {
            output_mode = match value.to_ascii_lowercase().as_str() {
                "table" => OutputMode::Table,
                "document" => OutputMode::Document,
                _ => return Err(invalid("HTML output must be table or document.")),
            };
            continue;
        }
        match flag {
            "--font-size" => {
                style.font_size_px = value
                    .parse::<i64>()
                    .map_err(|_| invalid(format!("{flag} requires an integer.")))?;
            }
            "--cell-padding" => {
                style.cell_padding_px = value
                    .parse::<i64>()
                    .map_err(|_| invalid(format!("{flag} requires an integer.")))?;
            }
            "--border-width" => {
                style.border_width_px = value
                    .parse::<i64>()
                    .map_err(|_| invalid(format!("{flag} requires an integer.")))?;
            }
            "--border-spacing" => {
                style.border_spacing_px = value
                    .parse::<i64>()
                    .map_err(|_| invalid(format!("{flag} requires an integer.")))?;
            }
            "--zebra" => {
                style.zebra_enabled = match value.to_lowercase().as_str() {
                    "1" | "true" | "yes" | "y" | "on" => true,
                    "0" | "false" | "no" | "n" | "off" => false,
                    _ => return Err(invalid(format!("Invalid boolean: {value}"))),
                };
            }
            "--first-column" => {
                style.first_column_enabled = match value.to_lowercase().as_str() {
                    "1" | "true" | "yes" | "y" | "on" => true,
                    "0" | "false" | "no" | "n" | "off" => false,
                    _ => return Err(invalid(format!("Invalid boolean: {value}"))),
                };
            }
            "--first-column-bg" => style.first_column_bg = value,
            "--hover" => {
                style.hover_enabled = match value.to_lowercase().as_str() {
                    "1" | "true" | "yes" | "y" | "on" => true,
                    "0" | "false" | "no" | "n" | "off" => false,
                    _ => return Err(invalid(format!("Invalid boolean: {value}"))),
                };
            }
            "--table-class" => style.table_class = value,
            "--font-family" => style.font_family = value,
            "--border-style" => style.border_style = value,
            "--border-color" => style.border_color = value,
            "--header-bg" => style.header_bg = value,
            "--header-text-color" => style.header_text_color = value,
            "--body-bg" => style.body_bg = value,
            "--zebra-bg" => style.zebra_bg = value,
            "--hover-bg" => style.hover_bg = value,
            "--border-collapse" => style.border_collapse = value,
            _ => return Err(invalid(format!("Unknown option: {flag}. See --help."))),
        }
    }
    if inputs.is_empty() {
        return Err(invalid("Choose at least one input CSV."));
    }
    if output.is_some() && inputs.len() != 1 {
        return Err(invalid("--output can only be used with one input CSV."));
    }
    style.validate()?;
    let mut failures = 0;
    for input in inputs {
        yacht_core::check(cancel)?;
        let source = path(&input);
        let target = output
            .as_deref()
            .map(path)
            .unwrap_or_else(|| files::default_output(&source));
        match files::convert_with_mode(
            &source,
            &target,
            &style,
            delimiter,
            overwrite,
            output_mode,
            cancel,
        ) {
            Ok(()) => println!(
                "Converted: {} -> {}",
                source.canonicalize().unwrap_or(source).display(),
                target.canonicalize().unwrap_or(target).display()
            ),
            Err(yacht_core::Error::Cancelled) => return Err(yacht_core::Error::Cancelled),
            Err(e) => {
                failures += 1;
                eprintln!("{}: {e}", input.to_string_lossy());
            }
        }
    }
    if failures > 0 {
        return Err(invalid(format!("{failures} file(s) failed.")));
    }
    Ok(())
}
fn main() {
    let cancelled = Arc::new(AtomicBool::new(false));
    let signal = cancelled.clone();
    if let Err(e) = ctrlc::set_handler(move || signal.store(true, Ordering::Relaxed)) {
        eprintln!("yacht: Cannot install cancellation handler: {e}");
        std::process::exit(1);
    }
    if let Err(e) = run(std::env::args_os().skip(1).collect(), &|| {
        cancelled.load(Ordering::Relaxed)
    }) {
        eprintln!("yacht: {e}");
        std::process::exit(if matches!(e, yacht_core::Error::Cancelled) {
            130
        } else {
            1
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn help_is_only_an_option_before_the_separator() {
        assert!(run(vec!["--help".into()], &|| false).is_ok());
        assert!(run(vec!["--".into(), "--help".into()], &|| false).is_err());
        // An option value is data, even when it happens to spell a help flag.
        assert!(run(vec!["--table-class".into(), "--help".into()], &|| false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn unix_preserves_literal_backslash_after_tilde() {
        let literal = OsStr::new(r"~\notes.csv");
        assert_eq!(
            expand_path(literal, || Some(OsString::from("/synthetic-home"))),
            PathBuf::from(literal)
        );
        assert_eq!(
            expand_path(OsStr::new("~/notes.csv"), || Some(OsString::from(
                "/synthetic-home"
            ))),
            PathBuf::from("/synthetic-home/notes.csv")
        );
    }

    #[cfg(unix)]
    #[test]
    fn accepts_native_input_and_output_paths() {
        use std::os::unix::ffi::OsStrExt;

        let input = OsStr::from_bytes(b"synthetic-\xff.csv");
        let output = OsStr::from_bytes(b"synthetic-\xfe.html");
        for prefix in ["--output=", "-o="] {
            let mut option = OsString::from(prefix);
            option.push(output);
            assert_eq!(strip_ascii_prefix(&option, prefix), Some(output));
            assert!(matches!(
                run(vec![input.into(), option], &|| true),
                Err(yacht_core::Error::Cancelled)
            ));
        }
        assert!(matches!(
            run(
                vec![input.into(), "--output".into(), output.into()],
                &|| true
            ),
            Err(yacht_core::Error::Cancelled)
        ));
    }
}
