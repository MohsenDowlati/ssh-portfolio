use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph},
};

use super::ACCENT;

const SKILLS: &[(&str, &[(&str, u8)])] = &[
    ("Languages", &[("Rust", 9), ("Python", 8), ("TypeScript", 6)]),
    ("Systems", &[("Linux", 8), ("Networking", 7), ("Docker", 8)]),
    ("Practices", &[("Testing", 8), ("CI/CD", 7), ("Observability", 6)]),
];

fn bar(level: u8) -> String {
    let n = level.min(10) as usize;
    format!("{}{}", "█".repeat(n), "░".repeat(10 - n))
}

pub fn draw(f: &mut Frame, area: Rect) {
    let mut lines: Vec<Line> = Vec::new();
    for (cat, items) in SKILLS {
        lines.push(Line::from(Span::styled(*cat, Style::new().fg(ACCENT).bold())));
        for (name, lvl) in *items {
            lines.push(Line::from(vec![
                Span::raw(format!("  {name:<16}")),
                Span::styled(bar(*lvl), Style::new().green()),
                Span::styled(format!(" {:>3}%", u16::from(*lvl.min(&10)) * 10), Style::new().dark_gray()),
            ]));
        }
        lines.push(Line::raw(""));
    }
    f.render_widget(Paragraph::new(lines).block(Block::bordered().title(" Skills ")), area);
}