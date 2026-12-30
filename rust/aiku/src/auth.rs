//! `aiku login` (RFC 8628 device flow) and `aiku logout` (RFC 7009 revocation).

use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

use crate::api::{Api, DeviceStart, TokenAnswer, Tokens, CLIENT_ID};
use crate::catalog::{self, Actor, Policy};
use crate::credentials::{self, Credentials, StoredMember};
use crate::error::{code, Failure};
use crate::session::Session;
use crate::{paths, term};

const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// Polls the token endpoint until the member approves, refuses or the code runs out.
/// `sleep` waits between polls (tests pass one that only records), `slow_down` adds five
/// seconds to the interval as RFC 8628 says.
pub fn poll(
    api: &Api,
    start: &DeviceStart,
    sleep: &mut dyn FnMut(Duration, Instant),
) -> Result<Tokens, Failure> {
    let mut interval = Duration::from_secs(start.interval.max(1));
    let deadline = Instant::now() + Duration::from_secs(start.expires_in.max(1));
    let mut network_errors = 0;
    loop {
        sleep(interval, deadline);
        if Instant::now() >= deadline {
            return Err(expired());
        }
        let answer = api.token(&[
            ("grant_type", DEVICE_GRANT),
            ("device_code", start.device_code.as_str()),
            ("client_id", CLIENT_ID),
        ]);
        match answer {
            Ok(TokenAnswer::Tokens(tokens)) => return Ok(tokens),
            Ok(TokenAnswer::Error { error, description }) => match error.as_str() {
                "authorization_pending" => {}
                "slow_down" => interval += Duration::from_secs(5),
                "expired_token" => return Err(expired()),
                "access_denied" => {
                    return Err(Failure::new(
                        code::LOGIN_FAILED,
                        "연결이 거부되었습니다. `aiku login`으로 다시 시도할 수 있습니다.",
                    ))
                }
                other => {
                    let more = description.map(|d| format!(": {d}")).unwrap_or_default();
                    return Err(Failure::new(
                        code::LOGIN_FAILED,
                        format!("로그인에 실패했습니다 ({other}{more})."),
                    ));
                }
            },
            Err(failure) if failure.code == code::NETWORK && network_errors < 3 => {
                network_errors += 1;
            }
            Err(failure) => return Err(failure),
        }
    }
}

fn expired() -> Failure {
    Failure::new(
        code::LOGIN_FAILED,
        "코드가 만료되었습니다. `aiku login`으로 다시 시도할 수 있습니다.",
    )
}

pub struct LoginOptions {
    pub open_browser: bool,
    /// Instructions go to stderr so stdout holds only the JSON answer.
    pub json: bool,
}

/// Runs the whole sign-in and saves the credentials. Returns the member signed in.
pub fn login(options: &LoginOptions) -> Result<Actor, Failure> {
    let base = paths::base_url();
    let api = Api::new(&base);
    let start = api.start_device()?;
    let url = start
        .verification_uri_complete
        .clone()
        .unwrap_or_else(|| start.verification_uri.clone());

    let to_stderr = options.json;
    let tty = if to_stderr {
        std::io::stderr().is_terminal()
    } else {
        term::stdout_is_tty()
    };
    let depth = if tty {
        crate::colors::Depth::detect()
    } else {
        crate::colors::Depth::None
    };
    let mut out: Box<dyn Write> = if to_stderr {
        Box::new(anstream::stderr())
    } else {
        Box::new(anstream::stdout())
    };
    let muted = term::fg(crate::colors::MUTED, depth);
    let accent = term::fg(crate::colors::GREEN, depth);

    let _ = writeln!(out);
    if tty && term::width() >= 44 {
        for line in term::logo_lines(38, depth) {
            let _ = writeln!(out, "  {line}");
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "  {}",
        term::paint(
            &format!(
                "{}에 로그인합니다",
                crate::cli::custom_base().unwrap_or_else(|| "aiku.kr".into())
            ),
            anstyle::Style::new().bold()
        )
    );
    let _ = writeln!(
        out,
        "  {}",
        term::paint(
            "브라우저에 표시된 코드가 아래 코드와 일치하는지 확인한 후 연결을 승인하세요.",
            muted
        )
    );
    let _ = writeln!(out);
    if tty && term::width() >= crate::bigtext::width(&start.user_code) + 4 {
        for line in term::big_code_lines(&start.user_code, depth) {
            let _ = writeln!(out, "  {line}");
        }
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "  코드  {}",
        term::paint(&start.user_code, anstyle::Style::new().bold())
    );
    let _ = writeln!(out, "  주소  {}", term::paint(&url, accent));
    let _ = writeln!(out);

    let opened = options.open_browser
        && std::env::var_os("AIKU_NO_BROWSER").is_none()
        && webbrowser::open(&url).is_ok();
    let note = if opened {
        "브라우저를 열었습니다. 열리지 않은 경우 위 주소로 접속하세요."
    } else {
        "브라우저에서 위 주소로 접속하세요. 다른 기기에서도 승인할 수 있습니다."
    };
    let _ = writeln!(out, "  {}", term::paint(note, muted));
    let _ = out.flush();

    let spinner_on = std::io::stderr().is_terminal();
    let mut frame = 0usize;
    let mut sleep = |interval: Duration, deadline: Instant| {
        if !spinner_on {
            std::thread::sleep(interval);
            return;
        }
        const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        let until = Instant::now() + interval;
        let mut err = anstream::stderr();
        while Instant::now() < until {
            let left = deadline.saturating_duration_since(Instant::now()).as_secs();
            let _ = write!(
                err,
                "\r  {} {}  ",
                term::paint(FRAMES[frame % FRAMES.len()], accent),
                term::paint(
                    &format!("승인 대기 중… {}:{:02} 남음", left / 60, left % 60),
                    muted
                )
            );
            let _ = err.flush();
            frame += 1;
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    let result = poll(&api, &start, &mut sleep);
    if spinner_on {
        let mut err = std::io::stderr();
        let _ = write!(err, "\r\x1b[2K");
        let _ = err.flush();
    }
    let tokens = result?;

    let creds = Credentials {
        base_url: base,
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token.unwrap_or_default(),
        expires_at: Credentials::expires_at_from_now(tokens.expires_in),
        member: StoredMember {
            id: String::new(),
            name: String::new(),
            level: String::new(),
        },
    };
    let mut session = Session::from_parts(api, creds);
    let loaded = catalog::load(&mut session, Policy::Revalidate)?;
    credentials::save(session.credentials())?;
    let actor = loaded.catalog.actor;
    let generation = actor
        .generation
        .as_deref()
        .map(|g| format!("{g}, "))
        .unwrap_or_default();
    let _ = writeln!(
        out,
        "  {} {}({}{})으로 로그인했습니다.",
        term::paint("✓", accent),
        actor.name,
        generation,
        catalog::level_label(&actor.level)
    );
    let _ = writeln!(
        out,
        "  {}",
        term::paint("명령 화면: aiku   명령 목록: aiku --help", muted)
    );
    let _ = out.flush();
    Ok(actor)
}

/// What `aiku logout` did.
pub enum LoggedOut {
    NotSignedIn,
    Done,
    /// Signed out here, but the server did not say that the tokens were revoked.
    DoneOffline,
}

impl LoggedOut {
    /// The word `aiku logout --json` answers with.
    pub fn state(&self) -> &'static str {
        match self {
            LoggedOut::NotSignedIn => "not_signed_in",
            LoggedOut::Done => "signed_out",
            LoggedOut::DoneOffline => "signed_out_offline",
        }
    }

    /// One line, which the command screen shows in its status bar.
    pub fn text(&self) -> &'static str {
        match self {
            LoggedOut::NotSignedIn => "로그인되어 있지 않습니다.",
            LoggedOut::Done => "로그아웃했습니다.",
            LoggedOut::DoneOffline => "로그아웃했습니다. 서버의 토큰 폐기는 확인되지 않았습니다.",
        }
    }
}

pub fn logout() -> Result<LoggedOut, Failure> {
    let Some(creds) = credentials::load() else {
        return Ok(LoggedOut::NotSignedIn);
    };
    let api = Api::new(&creds.base_url);
    // Both are tried: the access token must not live on because the first request failed.
    let refresh = api.revoke(&creds.refresh_token);
    let access = api.revoke(&creds.access_token);
    credentials::delete()?;
    catalog::forget_cache();
    Ok(if refresh.is_ok() && access.is_ok() {
        LoggedOut::Done
    } else {
        LoggedOut::DoneOffline
    })
}
