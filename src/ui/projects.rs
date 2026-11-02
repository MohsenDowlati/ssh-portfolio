use ratatui::{
    prelude::*,
    widgets::{Block, List, ListItem, ListState, Paragraph, Wrap},
};

use super::{sanitize, ACCENT};

pub struct Project {
    pub name: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub stack: &'static str,
    pub url: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        name: "ssh-portfolio",
        tagline: "This very site",
        description: "A zero-auth SSH server in Rust that renders a ratatui TUI. \
                      Single static binary, under 30 MB RAM, sandboxed by systemd.",
        stack: "Rust, russh, ratatui, tokio",
        url: "github.com/you/ssh-portfolio",
    },
    Project {
        name: "project-two",
        tagline: "Replace me",
        description: "Describe what it does, why it exists, and one number that proves it works.",
        stack: "Rust, SQLite",
        url: "github.com/you/project-two",
    },
    Project {
        name: "project-three",
        tagline: "Replace me too",
        description: "Another short, concrete description.",
        stack: "Python, FastAPI",
        url: "github.com/you/project-three",
    },
];

pub fn draw(f: &mut Frame, area: Rect, selected: usize) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(35), Constraint::Percentage(65)]).areas(area);

    let items = PROJECTS.iter().map(|p| ListItem::new(sanitize(p.name)));
    let list = List::new(items)
        .block(Block::bordered().title(" Projects (j/k) "))
        .highlight_style(Style::new().fg(Color::Black).bg(ACCENT).bold())
        .highlight_symbol("▶ ");
    let mut state = ListState::default().with_selected(Some(selected.min(PROJECTS.len() - 1)));
    f.render_stateful_widget(list, left, &mut state);

    let p = &PROJECTS[selected.min(PROJECTS.len() - 1)];
    let text = vec![
        Line::from(sanitize(p.name).cyan().bold()),
        Line::from(sanitize(p.tagline).dark_gray().italic()),
        Line::raw(""),
        Line::raw(sanitize(p.description)),
        Line::raw(""),
        Line::from(vec!["Stack: ".bold(), Span::raw(sanitize(p.stack))]),
        Line::from(vec!["Link:  ".bold(), Span::raw(sanitize(p.url))]),
    ];
    f.render_widget(
        Paragraph::new(text)
            .block(Block::bordered().title(" Details "))
            .wrap(Wrap { trim: true }),
        right,
    );
}