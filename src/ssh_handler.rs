use std::{
    io::{self, Write},
    net::SocketAddr,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use anyhow::{anyhow, Result};
use crossterm::{
    cursor::{Hide, Show},
    style::Print,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, layout::Rect, Terminal, TerminalOptions, Viewport};
use russh::{
    server::{self, Auth, Handle, Handler, Msg, Session},
    Channel, ChannelId, CryptoVec, Pty,
};
use tokio::{
    sync::{mpsc, OwnedSemaphorePermit, Semaphore},
    task::JoinHandle,
};

use crate::{
    app::{parse_keys, App},
    ui, IDLE_TIMEOUT,
};

const MAX_COLS: u32 = 300;
const MAX_ROWS: u32 = 100;
const OUT_QUEUE: usize = 64;

fn clamp_size(cols: u32, rows: u32) -> (u16, u16) {
    let c = if cols == 0 { 80 } else { cols.min(MAX_COLS) };
    let r = if rows == 0 { 24 } else { rows.min(MAX_ROWS) };
    (c as u16, r as u16)
}


pub struct PortfolioServer {
    limit: Arc<Semaphore>,
}

impl PortfolioServer {
    pub fn new(limit: Arc<Semaphore>) -> Self {
        Self { limit }
    }
}

impl server::Server for PortfolioServer {
    type Handler = SshSession;

    fn new_client(&mut self, _peer: Option<SocketAddr>) -> SshSession {
        SshSession::new(self.limit.clone().try_acquire_owned().ok())
    }

    fn handle_session_error(&mut self, _error: anyhow::Error) {
        // Per-session errors (client vanished, slow consumer) are routine. Not logged,
        // so we never store visitor IPs.
    }
}

enum Out {
    Data(Vec<u8>),
    Close,
}

struct TerminalHandle {
    tx: mpsc::Sender<Out>,
    buf: Vec<u8>,
}

impl Write for TerminalHandle {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let data = std::mem::take(&mut self.buf);
        self.tx
            .try_send(Out::Data(data))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "client too slow or gone"))
    }
}

fn spawn_forwarder(handle: Handle, channel: ChannelId) -> mpsc::Sender<Out> {
    let (tx, mut rx) = mpsc::channel::<Out>(OUT_QUEUE);
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            match msg {
                Out::Data(d) => {
                    if handle.data(channel, CryptoVec::from_slice(&d)).await.is_err() {
                        break;
                    }
                }
                Out::Close => {
                    let _ = handle.eof(channel).await;
                    let _ = handle.close(channel).await;
                    break;
                }
            }
        }
    });
    tx
}

fn spawn_watchdog(
    handle: Handle,
    channel: ChannelId,
    last: Arc<AtomicU64>,
    epoch: Instant,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let idle = epoch.elapsed().as_secs().saturating_sub(last.load(Ordering::Relaxed));
            if idle >= IDLE_TIMEOUT.as_secs() {
                let bye = b"\x1b[?25h\x1b[?1049l\r\nIdle for 5 minutes - disconnecting. Bye!\r\n";
                let _ = handle.data(channel, CryptoVec::from_slice(bye)).await;
                let _ = handle.eof(channel).await;
                let _ = handle.close(channel).await;
                break;
            }
        }
    })
}


type Term = Terminal<CrosstermBackend<TerminalHandle>>;

pub struct SshSession {
    _permit: Option<OwnedSemaphorePermit>,
    channel: Option<ChannelId>,
    size: Option<(u16, u16)>,
    app: App,
    terminal: Option<Term>,
    tx: Option<mpsc::Sender<Out>>,
    watchdog: Option<JoinHandle<()>>,
    last_activity: Arc<AtomicU64>,
    epoch: Instant,
}

impl SshSession {
    fn new(permit: Option<OwnedSemaphorePermit>) -> Self {
        Self {
            _permit: permit,
            channel: None,
            size: None,
            app: App::new(),
            terminal: None,
            tx: None,
            watchdog: None,
            last_activity: Arc::new(AtomicU64::new(0)),
            epoch: Instant::now(),
        }
    }

    fn touch(&self) {
        self.last_activity.store(self.epoch.elapsed().as_secs(), Ordering::Relaxed);
    }

    fn redraw(&mut self) -> Result<()> {
        if let Some(t) = self.terminal.as_mut() {
            t.draw(|f| ui::draw(f, &self.app))?;
        }
        Ok(())
    }

    fn teardown(&mut self, farewell: bool) -> bool {
        let mut ok = true;
        if let Some(w) = self.watchdog.take() {
            w.abort();
        }
        if let Some(mut term) = self.terminal.take() {
            if farewell {
                let _ = crossterm::execute!(
                    term.backend_mut(),
                    Show,
                    LeaveAlternateScreen,
                    Print("Thanks for visiting. Goodbye!\r\n")
                );
                ok = self.tx.as_ref().is_some_and(|tx| tx.try_send(Out::Close).is_ok());
            }
        }
        self.tx = None;
        ok
    }
}

impl Drop for SshSession {
    fn drop(&mut self) {
        // Connection dropped without a clean close: stop background work.
        if let Some(w) = self.watchdog.take() {
            w.abort();
        }
    }
}

impl Handler for SshSession {
    type Error = anyhow::Error;

    // Zero-auth: OpenSSH always tries "none" first, so visitors get no prompt.
    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::Accept)
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        if self._permit.is_none() || self.channel.is_some() {
            return Ok(false);
        }
        self.channel = Some(channel.id());
        Ok(true)
    }

    async fn pty_request(
        &mut self,
        channel: ChannelId,
        _term: &str,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(Pty, u32)],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if Some(channel) != self.channel {
            return Ok(());
        }
        self.size = Some(clamp_size(col_width, row_height));
        let _ = session.channel_success(channel);
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if Some(channel) != self.channel || self.terminal.is_some() {
            let _ = session.channel_failure(channel);
            return Ok(());
        }
        let _ = session.channel_success(channel);

        let Some((w, h)) = self.size else {
            let _ = session.data(channel, CryptoVec::from_slice(b"A PTY is required. Try: ssh -t <host>\r\n"));
            let _ = session.close(channel);
            return Ok(());
        };

        let tx = spawn_forwarder(session.handle(), channel);
        let backend = CrosstermBackend::new(TerminalHandle {
            tx: tx.clone(),
            buf: Vec::with_capacity(8 * 1024),
        });
        let mut term = Terminal::with_options(
            backend,
            TerminalOptions { viewport: Viewport::Fixed(Rect::new(0, 0, w, h)) },
        )?;
        crossterm::execute!(term.backend_mut(), EnterAlternateScreen, Hide)?;

        self.tx = Some(tx);
        self.terminal = Some(term);
        self.touch();
        self.redraw()?;
        self.watchdog = Some(spawn_watchdog(
            session.handle(),
            channel,
            self.last_activity.clone(),
            self.epoch,
        ));
        Ok(())
    }

    async fn window_change_request(
        &mut self,
        channel: ChannelId,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if Some(channel) != self.channel {
            return Ok(());
        }
        let (w, h) = clamp_size(col_width, row_height);
        self.size = Some((w, h));
        if let Some(t) = self.terminal.as_mut() {
            t.resize(Rect::new(0, 0, w, h))?;
        }
        self.redraw()
    }

    async fn data(
        &mut self,
        channel: ChannelId,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if Some(channel) != self.channel || self.terminal.is_none() {
            return Ok(());
        }
        self.touch();
        for key in parse_keys(data) {
            self.app.on_key(key);
        }
        if self.app.should_quit {
            if !self.teardown(true) {
                return Err(anyhow!("could not queue close (slow client)"));
            }
            return Ok(());
        }
        self.redraw()
    }

    // Explicitly refuse exec: `ssh host somecommand` fails fast instead of hanging.
    async fn exec_request(
        &mut self,
        channel: ChannelId,
        _data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let _ = session.channel_failure(channel);
        let _ = session.close(channel);
        Ok(())
    }

    async fn channel_eof(&mut self, channel: ChannelId, _s: &mut Session) -> Result<(), Self::Error> {
        if Some(channel) == self.channel {
            self.teardown(false);
        }
        Ok(())
    }

    async fn channel_close(&mut self, channel: ChannelId, _s: &mut Session) -> Result<(), Self::Error> {
        if Some(channel) == self.channel {
            self.teardown(false);
        }
        Ok(())
    }
}