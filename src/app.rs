use crate::ui::projects::PROJECTS;

const MAX_KEYS_PER_CHUNK: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    About,
    Projects,
    Skills,
    Contact,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::About, Tab::Projects, Tab::Skills, Tab::Contact];

    pub fn title(self) -> &'static str {
        match self {
            Tab::About => "[1] About",
            Tab::Projects => "[2] Projects",
            Tab::Skills => "[3] Skills",
            Tab::Contact => "[4] Contact",
        }
    }
    pub fn index(self) -> usize {
        self as usize
    }
    fn from_index(i: usize) -> Tab {
        Self::ALL[i % Self::ALL.len()]
    }
    fn next(self) -> Tab {
        Self::from_index(self.index() + 1)
    }
    fn prev(self) -> Tab {
        Self::from_index(self.index() + Self::ALL.len() - 1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Tab,
    BackTab,
    Up,
    Down,
    Left,
    Right,
    Enter,
    Esc,
    Quit, // Ctrl-C / Ctrl-D
}

pub struct App {
    pub tab: Tab,
    pub project: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self { tab: Tab::About, project: 0, should_quit: false }
    }

    pub fn on_key(&mut self, key: Key) {
        let in_projects = self.tab == Tab::Projects;
        match key {
            Key::Quit | Key::Char('q') => self.should_quit = true,
            Key::Char('1') => self.tab = Tab::About,
            Key::Char('2') => self.tab = Tab::Projects,
            Key::Char('3') => self.tab = Tab::Skills,
            Key::Char('4') => self.tab = Tab::Contact,
            Key::Tab | Key::Right | Key::Char('l') => self.tab = self.tab.next(),
            Key::BackTab | Key::Left | Key::Char('h') => self.tab = self.tab.prev(),
            Key::Down | Key::Char('j') if in_projects => {
                self.project = (self.project + 1).min(PROJECTS.len() - 1)
            }
            Key::Up | Key::Char('k') if in_projects => {
                self.project = self.project.saturating_sub(1)
            }
            _ => {}
        }
    }
}

pub fn parse_keys(buf: &[u8]) -> Vec<Key> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < buf.len() && out.len() < MAX_KEYS_PER_CHUNK {
        let b = buf[i];
        i += 1;
        match b {
            0x03 | 0x04 => out.push(Key::Quit),
            b'\t' => out.push(Key::Tab),
            b'\r' | b'\n' => out.push(Key::Enter),
            0x1b => {
                if matches!(buf.get(i), Some(b'[') | Some(b'O')) {
                    i += 1;
                    let start = i;
                    // parameter/intermediate bytes, length-capped
                    while i < buf.len() && i - start < 16 && (0x20..=0x3f).contains(&buf[i]) {
                        i += 1;
                    }
                    if let Some(&fin) = buf.get(i) {
                        i += 1;
                        match fin {
                            b'A' => out.push(Key::Up),
                            b'B' => out.push(Key::Down),
                            b'C' => out.push(Key::Right),
                            b'D' => out.push(Key::Left),
                            b'Z' => out.push(Key::BackTab),
                            _ => {}
                        }
                    }
                } else {
                    out.push(Key::Esc);
                }
            }
            0x20..=0x7e => out.push(Key::Char(b as char)),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arrows_and_vim() {
        assert_eq!(parse_keys(b"\x1b[A\x1b[B"), vec![Key::Up, Key::Down]);
        assert_eq!(parse_keys(b"jk"), vec![Key::Char('j'), Key::Char('k')]);
        assert_eq!(parse_keys(b"\x1b[1;5C"), vec![Key::Right]);
    }

    #[test]
    fn drops_garbage_and_caps_flood() {
        assert!(parse_keys(&[0x00, 0x07, 0xff, 0x9b]).is_empty());
        assert_eq!(parse_keys(&vec![b'j'; 10_000]).len(), MAX_KEYS_PER_CHUNK);
    }
}