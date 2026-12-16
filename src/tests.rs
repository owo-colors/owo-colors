use super::OwoColorize;
use super::colors::*;
use crate::Style;
use crate::colors::css::Lavender;
use crate::{AnsiColors, DynColors, ParseColorError};

#[test]
fn test_fg() {
    assert_eq!("test".fg::<Black>().to_string(), "\x1b[30mtest\x1b[39m");
    assert_eq!("blah blah".red().to_string(), "\x1b[31mblah blah\x1b[39m");
}

#[test]
fn test_bg() {
    assert_eq!("test".bg::<Black>().to_string(), "\x1b[40mtest\x1b[49m");
    assert_eq!(
        "blah blah".on_red().to_string(),
        "\x1b[41mblah blah\x1b[49m"
    );
}

#[test]
fn test_dyn_fg() {
    assert_eq!(
        "test".color(AnsiColors::Black).to_string(),
        "\x1b[30mtest\x1b[39m"
    );
    assert_eq!(
        "blah blah".color(AnsiColors::Red).to_string(),
        "\x1b[31mblah blah\x1b[39m"
    );
}

#[test]
fn test_dyn_bg() {
    assert_eq!(
        "test".on_color(AnsiColors::Black).to_string(),
        "\x1b[40mtest\x1b[49m"
    );
    assert_eq!(
        "blah blah".on_color(AnsiColors::Red).to_string(),
        "\x1b[41mblah blah\x1b[49m"
    );
}

#[test]
fn test_bg_effect() {
    let style = Style::new().underline().on_blue();
    assert_eq!("test".style(style).to_string(), "\x1b[44;4mtest\x1b[0m");

    let style = Style::new().italic().on_red();
    assert_eq!("test".style(style).to_string(), "\x1b[41;3mtest\x1b[0m");
}

#[test]
fn test_hex() {
    assert_eq!(format!("{:08X}", 0xa.red()), "\x1b[31m0000000A\x1b[39m");
}

#[test]
fn test_css_name() {
    assert_eq!(
        "test".fg::<Lavender>().to_string(),
        "\x1b[38;2;230;230;250mtest\x1b[39m"
    );
}

#[test]
fn test_parse() {
    macro_rules! assert_parse {
        ($($str:literal == $eq:expr),* $(,)?) => {
            $(
                assert_eq!($eq, $str.parse().unwrap());
             )*
        }
    }

    assert_parse!(
        "yellow" == DynColors::Ansi(AnsiColors::Yellow),
        "blue" == DynColors::Ansi(AnsiColors::Blue),
        "#eb4034" == DynColors::Rgb(235, 64, 52),
        "#000000" == DynColors::Rgb(0, 0, 0),
        "#FFFFFF" == DynColors::Rgb(255, 255, 255),
        "#1a2B3c" == DynColors::Rgb(0x1a, 0x2b, 0x3c),
        "#000" == DynColors::Rgb(0, 0, 0),
        "#fff" == DynColors::Rgb(255, 255, 255),
        "#1aB" == DynColors::Rgb(0x11, 0xaa, 0xbb),
    );
}

#[test]
fn test_parse_short_hex_formats_color() {
    let color = "#3aF".parse::<DynColors>().unwrap();
    assert_eq!(
        "test".color(color).to_string(),
        "\x1b[38;2;51;170;255mtest\x1b[39m"
    );
    assert_eq!(
        "test".on_color(color).to_string(),
        "\x1b[48;2;51;170;255mtest\x1b[49m"
    );
}

#[test]
fn test_parse_hex_every_byte_value() {
    for value in 0..=u8::MAX {
        for (input, expected) in [
            (format!("#{value:02x}0000"), DynColors::Rgb(value, 0, 0)),
            (format!("#00{value:02X}00"), DynColors::Rgb(0, value, 0)),
            (format!("#0000{value:02x}"), DynColors::Rgb(0, 0, value)),
        ] {
            assert_eq!(
                input.parse::<DynColors>().ok(),
                Some(expected),
                "parsing {input:?}"
            );
        }
    }
}

#[test]
fn test_parse_invalid_hex_no_panic() {
    for invalid in [
        "",
        "#",
        "#12",
        "#1234",
        "#12345678",
        "#aG9",
        "#12345",
        "#1234567",
        "#gggggg",
        // 7-byte strings with multi-byte UTF-8 characters whose boundaries
        // do not align with byte indices 1, 3, or 5.
        "#\u{00e9}\u{00e9}\u{00e9}",
        "#a\u{1f600}b",
        "#0\u{00e9}000",
        "#000\u{00e9}0",
        // Sign characters aren't hex digits (some of these were previously
        // accepted).
        "#+1+2+3",
        "#00+100",
        "#-1-2-3",
        "##12345",
        "# 12345",
    ] {
        assert_eq!(
            invalid.parse::<DynColors>(),
            Err(ParseColorError),
            "expected Err for {invalid:?}"
        );
    }
}

#[test]
fn test_parse_error_display() {
    assert_eq!(
        ParseColorError.to_string(),
        "invalid color: expected an ANSI color name such as \"red\" or \"bright blue\", \
         or a hex color such as \"#ff0000\"",
    );
}

#[test]
fn test_parse_error_into_boxed_error() {
    fn parse(input: &str) -> Result<DynColors, Box<dyn std::error::Error>> {
        Ok(input.parse::<DynColors>()?)
    }

    assert_eq!(parse("red").unwrap(), DynColors::Ansi(AnsiColors::Red));
    let error = parse("not a color").unwrap_err();
    assert_eq!(
        error.downcast_ref::<ParseColorError>(),
        Some(&ParseColorError)
    );
}

#[test]
fn default_color() {
    assert_eq!(
        format_args!("red red red {} no color", "default color".default_color())
            .red()
            .to_string(),
        "\x1b[31mred red red \x1b[39mdefault color\x1b[39m no color\x1b[39m"
    );
}
