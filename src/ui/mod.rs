pub mod about;
pub mod contact;
pub mod projects;
pub mod skills;

use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph, Tabs, Wrap},
};

use crate::app::{App, Tab};

pub const MIN_W: u16 = 80;
pub const MIN_H: u16 = 24;
pub const ACCENT: Color = Color::Cyan;

pub fn sanitize(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();
    if area.width < MIN_W || area.height < MIN_H {
        return too_small(f, area);
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
        .areas(area);

    let tabs = Tabs::new(Tab::ALL.iter().map(|t| t.title()))
        .select(app.tab.index())
        .block(Block::bordered().title(" MohsenDowlati@portfolio "))
        .style(Style::new().gray())
        .highlight_style(Style::new().fg(Color::Black).bg(ACCENT).bold())
        .divider("│");
    f.render_widget(tabs, header);

    match app.tab {
        Tab::About => about::draw(f, body),
        Tab::Projects => projects::draw(f, body, app.project),
        Tab::Skills => skills::draw(f, body),
        Tab::Contact => contact::draw(f, body),
    }

    f.render_widget(
        Paragraph::new(" 1-4 jump · ←/→ or h/l switch tab · ↑/↓ or j/k select · q quit ")
            .style(Style::new().dark_gray())
            .alignment(Alignment::Center),
        footer,
    );
}

fn too_small(f: &mut Frame, area: Rect) {
    let msg = format!(
        "Terminal too small (Current: {}x{}, Min: {}x{})",
        area.width, area.height, MIN_W, MIN_H
    );
    let [_, mid, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Fill(1),
    ])
        .areas(area);
    f.render_widget(
        Paragraph::new(msg).alignment(Alignment::Center).wrap(Wrap { trim: true }),
        mid,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_escapes() {
        assert_eq!(sanitize("a\x1b[31mb\u{9b}c\x7f"), "a[31mbc");
    }

    #[test]
    fn static_content_has_no_control_chars() {
        for p in projects::PROJECTS {
            for s in [p.name, p.tagline, p.description, p.stack, p.url] {
                assert_eq!(sanitize(s), s);
            }
        }
    }
}