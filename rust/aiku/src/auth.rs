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
                        "연결을 거절했습니다. 다시 하려면 `aiku login`을 실행하세요.",
                    ))
                }
                other => {
                    let more = description.map(|d| format!(": {d}")).unwrap_or_default();
                    return Err(Failure::new(
                        code::LOGIN_FAILED,
                        format!("로그인하지 못했습니다 ({other}{more})."),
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
        "코드가 만료되었습니다. `aiku login`을 다시 실행하세요.",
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
            "브라우저에서 아래 코드가 보이는지 확인하고 연결을 누르세요.",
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
        "브라우저를 열었습니다. 열리지 않았다면 위 주소를 직접 여세요."
    } else {
        "위 주소를 브라우저에서 여세요. 휴대폰으로 열어도 됩니다."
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
                    &format!("연결을 기다리는 중… {}:{:02} 남음", left / 60, left % 60),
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
        term::paint(
            "`aiku`로 명령 화면을 열거나 `aiku --help`로 명령을 보세요.",
            muted
        )
    );
    let _ = out.flush();
    Ok(actor)
}

/// What `aiku logout` did.
pub enum LoggedOut {
    NotSignedIn,
    Done,
    /// Signed out here, but the server could not be told.
    DoneOffline,
}

pub fn logout() -> Result<LoggedOut, Failure> {
    let Some(creds) = credentials::load() else {
        return Ok(LoggedOut::NotSignedIn);
    };
    let api = Api::new(&creds.base_url);
    let told = api.revoke(&creds.refresh_token).is_ok() && api.revoke(&creds.access_token).is_ok();
    credentials::delete()?;
    catalog::forget_cache();
    Ok(if told {
        LoggedOut::Done
    } else {
        LoggedOut::DoneOffline
    })
}
