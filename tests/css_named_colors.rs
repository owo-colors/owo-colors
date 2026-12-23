use owo_colors::{CssColors, OwoColorize};

#[test]
fn cyan_foreground_renders_css_value() {
    let rendered = format!("{}", "x".color(CssColors::Cyan));
    assert_eq!(rendered, "\u{1b}[38;2;000;255;255mx\u{1b}[39m");
}

#[test]
fn cyan_foreground_matches_aqua() {
    let cyan = format!("{}", "x".color(CssColors::Cyan));
    let aqua = format!("{}", "x".color(CssColors::Aqua));
    assert_eq!(cyan, aqua);
}

#[test]
fn cyan_background_renders_css_value() {
    let rendered = format!("{}", "x".on_color(CssColors::Cyan));
    assert_eq!(rendered, "\u{1b}[48;2;000;255;255mx\u{1b}[49m");
}
