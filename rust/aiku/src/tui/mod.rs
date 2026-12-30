//! `aiku` with no arguments: the command screen (ratatui over crossterm).

pub mod app;
pub mod prompt;
pub mod theme;
pub mod view;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};

use crate::auth::{self, LoggedOut, LoginOptions};
use crate::catalog::{self, Catalog, Policy};
use crate::colors::Depth;
use crate::error::{code, Failure};
use crate::session::Session;

pub use app::{App, Executor, Exit};
pub use theme::Theme;

/// The signed-in catalog and a way to run operations, or neither when signed out.
fn signed_in() -> Result<(Option<Catalog>, Option<Executor>), Failure> {
    let Ok(mut session) = Session::open() else {
        return Ok((None, None));
    };
    match catalog::load(&mut session, Policy::CacheFirst) {
        Ok(loaded) => {
            let shared = Arc::new(Mutex::new(session));
            let executor: Executor = Arc::new(move |name, args| {
                let mut session = shared
                    .lock()
                    .map_err(|_| Failure::new(code::LOCAL, "자격 증명을 읽을 수 없습니다."))?;
                session.call(name, args)
            });
            Ok((Some(loaded.catalog), Some(executor)))
        }
        Err(failure) if failure.code == code::UNAUTHENTICATED => Ok((None, None)),
        Err(failure) => Err(failure),
    }
}

/// Opens the screen; signing in from it leaves the screen for the device flow and comes back.
pub fn launch() -> Result<i32, Failure> {
    let theme = Theme::new(Depth::detect());
    let mut notice = None;
    loop {
        let (catalog, executor) = signed_in()?;
        let mut app = App::new(catalog, theme, executor);
        app.status = notice.take();
        match run(app).map_err(Failure::local)? {
            Exit::Quit => return Ok(0),
            Exit::Login => {
                auth::login(&LoginOptions {
                    open_browser: true,
                    json: false,
                })?;
                notice = Some(("로그인했습니다.".to_string(), false));
            }
            Exit::Logout => {
                let outcome = auth::logout()?;
                let unsure = matches!(outcome, LoggedOut::DoneOffline);
                notice = Some((outcome.text().to_string(), unsure));
            }
        }
    }
}

fn run(mut app: App) -> std::io::Result<Exit> {
    let mut terminal = ratatui::try_init()?;
    let outcome = (|| loop {
        terminal.draw(|frame| view::draw(frame, &mut app))?;
        if event::poll(Duration::from_millis(80))? {
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => app.on_key(key),
                _ => {}
            }
        }
        app.on_tick();
        if let Some(exit) = app.exit.take() {
            return Ok(exit);
        }
    })();
    ratatui::restore();
    outcome
}
