use ratatui::{
    prelude::*,
    widgets::{Block, Paragraph, Wrap},
};
use std::sync::OnceLock;

use super::ACCENT;

const AVATAR: &[&str] = &[
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⢸⢸⣱⢽⢮⢣⢓⢕⢕⠕⡅⡣⠱⡨⢂⠅⠂⠂⡐⠀⡂⠐⢐⠐⠄⠐⡐⠐⡀⢂⠠⠠⠀⡀⠀⠀⠀⢀⠀⡀⠁⢇⢧⠣⢂⢂⢁⠂⡕⣑⢽⢯⣫⢿",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡯⡪⡣⣗⢏⢎⢎⠪⡊⠢⡑⠔⠌⡊⢄⠡⠀⠄⠁⠀⠠⠐⠈⡀⠌⠌⡀⢂⢐⠐⠠⠀⠂⠐⠀⠀⠁⠀⡀⠀⠀⠈⠀⡁⡃⢆⡂⡂⢅⢣⢪⡺⣝⣞⡿",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡳⡕⡝⡜⢜⠰⡸⠸⡘⢌⢂⢅⢃⢢⠱⠨⢐⠀⡂⡈⠀⠄⠂⠠⠐⠐⡠⠂⠅⠌⡈⠠⠀⠠⠀⠀⠀⠀⠀⠀⠐⠀⠀⠠⠠⢑⠐⢄⢣⢪⢺⣺⡳⣳⣟",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡽⣸⢪⠪⡂⡣⡑⠅⠕⡁⠆⡢⢑⢐⠅⢅⢂⢂⠢⡂⡁⡐⠀⠄⠈⠄⠠⢈⠀⠄⠀⠄⠂⠀⠀⠀⠀⠀⠀⠀⠀⠀⠁⠀⠀⠂⢅⢊⢆⢯⣳⣗⡯⣗⡿",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡏⡎⡎⡢⡑⡨⠐⠡⢁⠢⢑⠌⡆⢇⢎⢆⢦⡢⡕⡌⢄⠂⠅⡈⠄⠨⠐⡀⡂⠄⠅⠄⠄⠂⡀⠠⠀⠀⠀⠀⠀⠀⠀⠀⠀⠁⠌⡪⡳⣫⡷⣟⡮⣷⣻",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡏⡎⣶⣿⡳⡠⠈⠂⠅⠢⡑⡕⣝⢮⣫⢯⣳⢽⣺⣪⡳⡬⣢⣐⠨⡐⡕⡌⡎⡪⡱⡑⡅⢅⢐⠀⠄⠀⠀⠀⠀⠀⠀⠁⠀⠀⠂⡊⣎⢿⢽⡿⣝⢾⣽",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⣕⢂⢟⣷⣫⠦⡐⠈⠀⢁⠸⡸⣳⢽⣺⡽⣽⣝⢾⣜⢮⣳⣣⡳⣹⢸⢸⢸⡸⡸⡨⡒⡌⡢⡂⠅⢂⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢊⢖⢯⣻⡿⡵⣻⢾",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡗⡅⡪⣿⣽⣳⣐⠀⡈⠀⢸⡸⡵⣻⣺⡽⣞⣮⢷⢽⣕⢧⡣⣏⢎⡎⡇⣇⢇⢇⢇⢇⢕⢌⠢⠑⠠⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠂⣯⣻⣺⡿⣝⣽⣻",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡽⡘⣜⠼⣷⡿⣮⢢⢀⠀⢕⡵⣫⣗⣟⣾⣻⢾⣽⣳⡳⣳⡹⡪⡧⡳⣝⢼⢜⡼⣪⢺⠸⡐⡅⠅⠅⠠⠀⠀⠀⠀⠀⠀⠀⢀⠂⣸⣺⣺⢾⣟⣞⢮⡿",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣯⣯⡗⡕⡕⣻⣿⣯⢷⡱⡀⣳⠝⡚⢊⠓⢕⠫⡛⢞⠮⡺⡕⣝⢮⡫⡯⣺⢹⢱⠹⡘⠌⠈⠀⠀⠈⠀⠀⠀⠀⠀⠀⠐⠈⢀⢆⢜⣾⣺⣳⡿⣿⠼⡽⣽",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡾⣯⣗⡕⡬⢷⡿⣯⢷⡱⡳⣳⢪⠐⠐⡀⡀⠀⢀⠠⠈⢌⠪⡪⡪⡚⢌⠊⠀⠁⠀⠀⠀⠀⠁⠨⠐⠈⠠⠀⠀⠀⠰⡌⣞⣼⡽⣾⣳⢷⣿⢿⡸⣝⡾",
r"⣿⣿⣿⣿⣿⣿⣿⣿⣿⡏⣿⣷⢿⡜⡜⣟⣿⣻⡮⡪⡳⣕⣜⢬⠺⡰⡨⠰⡈⢢⢡⢣⣎⢦⢑⠐⠈⠀⡑⠤⠠⡂⠕⠀⡀⠂⡁⠐⡈⢀⡀⢄⣞⣾⢷⡿⣯⢿⡽⣾⣟⢮⣳⣟",
r"⣿⣿⡿⣿⡿⣿⡿⣿⣿⡧⡙⣾⡿⣽⣎⢎⢿⣻⣽⡎⣎⢺⢮⣇⢇⠢⡂⢅⢢⡱⣕⣗⣯⣗⢕⠨⡀⡁⠄⠨⢀⠂⡐⡀⡂⠅⠄⠅⣶⣟⡿⣯⢿⣽⣟⣿⡽⣯⣟⣿⣗⢗⣗⣯",
r"⣟⡾⡽⡳⡫⢣⢉⠡⢙⠎⢎⢎⢿⡿⣾⣳⢕⣿⣿⣳⢕⣕⣓⢗⣝⢜⢼⢜⡵⣻⣺⣳⡿⣞⡕⢅⠢⡊⢌⢪⢠⢑⠔⡰⠨⡨⠨⠨⠛⠓⠛⠙⠛⠺⠳⡯⣟⣗⢷⢿⣞⢵⣳⣻",
r"⡣⠣⡃⢇⢑⠕⡐⠄⡂⠌⢂⠅⠍⢿⣿⣽⢿⣿⣟⡮⣳⢱⢕⢇⡗⡽⣕⡝⡎⡗⣽⢷⢿⣻⢎⢆⠕⡈⡢⢱⢘⢔⢱⠨⡨⢐⠡⠀⠀⠀⠀⠀⠀⠀⠀⠈⡈⠪⢯⢿⣏⣗⡽⣾",
r"⢌⢊⠌⡐⡐⡐⢌⠐⠀⢂⠠⠈⠌⠀⠻⣾⣿⣿⡷⣯⡣⡣⣳⣷⢷⣳⡳⣫⢳⢕⢯⡻⣻⢽⢝⡜⢔⢠⢈⠢⢣⢑⢢⢑⠌⠔⡈⠀⠀⠈⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⡁⠓⠽⣳",
r"⠌⡂⡂⡂⠂⠂⠅⡐⠀⠀⠄⠀⠂⠁⣞⡯⡫⣿⢯⣗⢵⢱⣿⣿⣝⢖⠕⢕⠕⢝⢜⢜⢜⢜⠱⡑⡑⠨⠠⡡⢑⠌⢆⠕⡈⠢⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠑",
r"⠨⢂⠐⡀⢁⠈⢀⠐⡀⠀⠀⠂⠀⠀⣿⢝⢜⢜⡿⣮⢣⢿⣿⡗⡇⡕⢌⠢⡑⡑⡜⡜⢜⢌⢆⠀⠀⠄⢁⠂⢁⢊⠢⡑⠨⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⢐⠀⠂⠐⠀⠀⠀⠀⠀⡁⠀⠀⠂⠀⢸⡽⡸⡸⣯⣗⢗⣿⣟⢎⢎⢎⢎⢎⢜⢔⢕⢜⡜⡔⡕⢅⠂⡐⠀⠐⢀⠐⡐⡈⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⠠⠈⡀⠁⠀⠁⠀⠀⠀⠀⠐⠀⠀⡀⠐⣯⢇⠇⣟⣮⡣⢳⢯⢪⠸⡪⡪⡪⡪⡪⣎⢧⢳⡱⡱⡱⡡⡀⠂⡁⠠⠐⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⠀⠄⠐⠀⡀⠀⠀⠀⠀⠀⠀⠂⠀⠀⠀⠘⢵⣑⢹⣳⡝⢌⢯⢆⢣⢣⢱⢸⢸⡸⣪⢞⣕⢧⢳⢑⢅⢇⢆⠀⠂⠐⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⠀⠄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀⠀⠈⢞⡖⡜⡌⣆⢗⢕⢵⢱⢱⢨⠢⡫⣺⢕⣗⢽⡸⡸⡰⡱⡱⡱⡄⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⠀⠀⠠⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢯⡺⣕⢮⢳⢝⣎⢇⢇⢇⢇⢣⢫⣗⡽⣵⡳⡹⡨⡪⡮⡳⣝⡲⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀",
r"⠀⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠁⠃⠏⡎⡇⡇⡇⡇⡣⡱⢱⠨⡺⡽⡮⣳⢹⢜⣝⢮⣻⣪⢞⡮⡦⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀"
];

const INVERT_ART: bool = false;

const MIN_TEXT_W: u16 = 36;

const FACTS: &[(&str, &str)] = &[
    ("Role", "Software Lead Engineer"),
    ("Focus", "Golang, Rust, Python, NEXT.js/React, ML/DL, DevOps"),
    ("Currently", "Architecting Scalable Ecosystems"),
    ("Always Open To", "Interesting engineering challenges & great ice cream"),
];

fn invert_braille(c: char) -> char {
    match c as u32 {
        o @ 0x2800..=0x28FF => char::from_u32(0x2800 + (0xFF ^ (o - 0x2800))).unwrap_or(c),
        _ => c,
    }
}

fn avatar_lines() -> &'static [String] {
    static ART: OnceLock<Vec<String>> = OnceLock::new();
    ART.get_or_init(|| {
        AVATAR
            .iter()
            .map(|l| {
                l.chars()
                    .map(|c| if INVERT_ART { invert_braille(c) } else { c })
                    .map(|c| if c == '\u{2800}' { ' ' } else { c })
                    .collect()
            })
            .collect()
    })
}

pub fn draw(f: &mut Frame, area: Rect) {
    let block = Block::bordered().title(" About ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let art = avatar_lines();
    let art_w = art.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;
    let art_h = art.len() as u16;
    let art_col = art_w + 2; // 1 column of padding each side

    // Side by side only if the art fits fully AND the text keeps a usable width.
    let show_art = art_h > 0 && inner.width >= art_col + MIN_TEXT_W && inner.height >= art_h;

    let right = if show_art {
        let [left, right] =
            Layout::horizontal([Constraint::Length(art_col), Constraint::Min(0)]).areas(inner);
        let lines: Vec<Line> = art.iter().map(|l| Line::from(l.as_str())).collect();
        let pad = (left.height - art_h) / 2; // vertical centering; safe because height >= art_h
        let art_area = Rect { x: left.x + 1, y: left.y + pad, width: art_w, height: art_h };
        f.render_widget(Paragraph::new(lines).style(Style::new().fg(ACCENT)), art_area);
        right
    } else {
        inner
    };

    let kw = FACTS.iter().map(|(k, _)| k.chars().count()).max().unwrap_or(0) + 2;
    let mut text = vec![
        Line::from("Mohsen Dowlati".cyan().bold()),
        Line::from("Software Engineer".dark_gray()),
        Line::raw(""),
        Line::raw("Welcome! I’m passionate about building high-performance software from the ground up."),
        Line::raw("As a fun demonstration, this very portfolio is powered by a single Rust binary delivering a TUI experience straight over SSH."),
        Line::raw(""),
        Line::from("Quick facts".bold().underlined()),
    ];
    for (k, v) in FACTS {
        text.push(Line::from(vec![
            Span::styled(format!("  {k:<kw$}"), Style::new().fg(ACCENT).bold()),
            Span::raw(*v),
        ]));
    }
    f.render_widget(Paragraph::new(text).wrap(Wrap { trim: false }), right);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::sanitize;

    #[test]
    fn static_text_has_no_control_chars() {
        for l in AVATAR {
            assert!(l.chars().all(|c| !c.is_control()));
        }
        for (k, v) in FACTS {
            assert_eq!(sanitize(k), *k);
            assert_eq!(sanitize(v), *v);
        }
    }
}