use std::sync::OnceLock;

use qrcode::{Color as Q, EcLevel, QrCode};
use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph},
};

use super::ACCENT;

const QR_URL: &str = "https://github.com/you";

fn qr_lines() -> &'static [String] {
    static QR: OnceLock<Vec<String>> = OnceLock::new();
    QR.get_or_init(|| {
        let Ok(code) = QrCode::with_error_correction_level(QR_URL, EcLevel::L) else {
            return vec![];
        };
        let (n, q) = (code.width(), 4usize); // 4-module quiet zone
        let size = n + 2 * q;
        let dark = |x: usize, y: usize| {
            x >= q && y >= q && x < q + n && y < q + n && code[(x - q, y - q)] == Q::Dark
        };
        // Two QR rows per terminal row using half blocks. Rendered black-on-white
        // (explicit colors) so it scans on both light and dark themes.
        (0..size)
            .step_by(2)
            .map(|y| {
                (0..size)
                    .map(|x| match (dark(x, y), dark(x, y + 1)) {
                        (false, false) => ' ',
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                    })
                    .collect()
            })
            .collect()
    })
}

pub fn draw(f: &mut Frame, area: Rect) {
    let qr = qr_lines();
    let qr_w = qr.first().map_or(0, |l| l.chars().count() as u16) + 2;
    let show_qr = !qr.is_empty() && area.height >= qr.len() as u16 + 2 && area.width >= qr_w + 30;

    let [left, right] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(if show_qr { qr_w } else { 0 }),
    ])
        .areas(area);

    let row = |k: &'static str, v: &'static str| {
        Line::from(vec![Span::styled(format!("  {k:<10}"), Style::new().fg(ACCENT).bold()), Span::raw(v)])
    };
    let text = vec![
        Line::raw(""),
        row("Email", "you@yourdomain.com"),
        row("GitHub", "github.com/you"),
        row("LinkedIn", "linkedin.com/in/you"),
        row("Web", "yourdomain.com"),
        Line::raw(""),
        Line::from("  Fastest way to reach me: email.".dark_gray()),
    ];
    f.render_widget(Paragraph::new(text).block(Block::bordered().title(" Contact ")), left);

    if show_qr {
        let lines: Vec<Line> = qr.iter().map(|l| Line::raw(l.as_str())).collect();
        f.render_widget(
            Paragraph::new(lines)
                .style(Style::new().fg(Color::Black).bg(Color::White))
                .block(Block::bordered().title(" Scan ")),
            right,
        );
    }
}