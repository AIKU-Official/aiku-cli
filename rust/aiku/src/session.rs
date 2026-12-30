//! A signed-in member: their credentials and the gateway, with the access token kept
//! fresh (refreshed under a minute before it runs out, and once more on a 401).

use std::time::Duration;

use serde_json::Value;

use crate::api::{Api, CallAnswer, CatalogAnswer, TokenAnswer, CLIENT_ID};
use crate::catalog::Actor;
use crate::credentials::{self, Credentials, StoredMember};
use crate::error::{code, Failure};
use crate::paths;

/// The wait before a refresh that did not get through is tried once more.
const RETRY_AFTER: Duration = Duration::from_millis(500);

pub struct Session {
    api: Api,
    creds: Credentials,
}

impl Session {
    /// The saved sign-in for `AIKU_URL`, or a failure that says to run `aiku login`.
    pub fn open() -> Result<Session, Failure> {
        let base = paths::base_url();
        let creds = credentials::load().ok_or_else(Failure::sign_in_first)?;
        if creds.base_url.trim_end_matches('/') != base {
            return Err(Failure::new(
                code::UNAUTHENTICATED,
                format!(
                    "저장된 자격 증명은 {}용입니다. {base}에 연결하려면 `aiku login`으로 재인증하세요.",
                    creds.base_url
                ),
            ));
        }
        Ok(Session {
            api: Api::new(&base),
            creds,
        })
    }

    pub fn from_parts(api: Api, creds: Credentials) -> Session {
        Session { api, creds }
    }

    pub fn api(&self) -> &Api {
        &self.api
    }

    pub fn member(&self) -> &StoredMember {
        &self.creds.member
    }

    pub fn credentials(&self) -> &Credentials {
        &self.creds
    }

    fn access_token(&mut self) -> Result<String, Failure> {
        if self.creds.needs_refresh() {
            self.refresh()?;
        }
        Ok(self.creds.access_token.clone())
    }

    /// Takes the pair on disk when it is another one and not older: the MCP server or
    /// another `aiku` has traded the refresh token held here, which is of no more use. That
    /// pair may have run out too, and then it is the one to trade. Answers whether its
    /// access token can be used as it is.
    fn adopt(&mut self, disk: Option<Credentials>) -> bool {
        let Some(disk) = disk else {
            return false;
        };
        if disk.base_url != self.creds.base_url
            || disk.refresh_token == self.creds.refresh_token
            || disk.older_than(&self.creds)
        {
            return false;
        }
        self.creds = disk;
        !self.creds.needs_refresh()
    }

    /// Trades the refresh token for new tokens. Refresh tokens rotate, and the MCP server
    /// may share the file, so a newer pair already on disk is taken first. Only the
    /// server's refusal ends the sign-in; when it cannot be reached or cannot answer, the
    /// request is tried once more and the saved sign-in is kept.
    pub fn refresh(&mut self) -> Result<(), Failure> {
        if self.adopt(credentials::load()) {
            return Ok(());
        }
        let form = [
            ("grant_type", "refresh_token"),
            ("refresh_token", self.creds.refresh_token.as_str()),
            ("client_id", CLIENT_ID),
        ];
        let answer = self.api.token(&form).or_else(|_| {
            std::thread::sleep(RETRY_AFTER);
            self.api.token(&form)
        })?;
        match answer {
            TokenAnswer::Tokens(tokens) => {
                self.creds.access_token = tokens.access_token;
                if let Some(refresh) = tokens.refresh_token {
                    self.creds.refresh_token = refresh;
                }
                self.creds.expires_at = Credentials::expires_at_from_now(tokens.expires_in);
                credentials::save(&self.creds)?;
                Ok(())
            }
            TokenAnswer::Error { .. } => Err(Failure::sign_in_again()),
        }
    }

    /// Keeps the saved name and level in step with what the gateway says now.
    pub fn remember_actor(&mut self, actor: &Actor) {
        let member = StoredMember {
            id: actor.id.clone(),
            name: actor.name.clone(),
            level: actor.level.clone(),
        };
        if member != self.creds.member {
            self.creds.member = member;
            let _ = credentials::save(&self.creds);
        }
    }

    pub fn catalog(&mut self, etag: Option<&str>) -> Result<CatalogAnswer, Failure> {
        let token = self.access_token()?;
        match self.api.catalog(&token, etag)? {
            CatalogAnswer::Unauthorized => {
                self.refresh()?;
                match self.api.catalog(&self.creds.access_token, etag)? {
                    CatalogAnswer::Unauthorized => Err(Failure::sign_in_again()),
                    answer => Ok(answer),
                }
            }
            answer => Ok(answer),
        }
    }

    pub fn call(&mut self, name: &str, args: &Value) -> Result<Value, Failure> {
        let token = self.access_token()?;
        let answer = match self.api.call(&token, name, args)? {
            CallAnswer::Unauthorized => {
                self.refresh()?;
                self.api.call(&self.creds.access_token, name, args)?
            }
            answer => answer,
        };
        match answer {
            CallAnswer::Result(value) => Ok(value),
            CallAnswer::Failed(failure) => Err(failure),
            CallAnswer::Unauthorized => Err(Failure::sign_in_again()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(refresh_token: &str, expires_at: &str) -> Credentials {
        Credentials {
            base_url: "https://aiku.kr".into(),
            access_token: "a".into(),
            refresh_token: refresh_token.into(),
            expires_at: expires_at.into(),
            member: StoredMember {
                id: "m-1".into(),
                name: "홍길동".into(),
                level: "general".into(),
            },
        }
    }

    #[test]
    fn a_newer_pair_on_disk_is_taken_even_when_it_has_run_out() {
        let held = pair("r-1", "2000-01-01T00:00:00Z");
        let mut session = Session::from_parts(Api::new("https://aiku.kr"), held);
        // Run out as well: its refresh token is the one to trade.
        assert!(!session.adopt(Some(pair("r-2", "2000-01-01T01:00:00Z"))));
        assert_eq!(session.credentials().refresh_token, "r-2");
        // Still good: nothing to trade.
        assert!(session.adopt(Some(pair("r-3", "2999-01-01T00:00:00Z"))));
        assert_eq!(session.credentials().refresh_token, "r-3");
    }

    #[test]
    fn a_pair_that_is_older_or_of_another_server_is_not_taken() {
        let held = pair("r-2", "2000-01-01T01:00:00Z");
        let mut session = Session::from_parts(Api::new("https://aiku.kr"), held);
        assert!(!session.adopt(None));
        assert!(!session.adopt(Some(pair("r-1", "2000-01-01T00:00:00Z"))));
        let mut other = pair("r-9", "2999-01-01T00:00:00Z");
        other.base_url = "http://localhost:3000".into();
        assert!(!session.adopt(Some(other)));
        assert_eq!(session.credentials().refresh_token, "r-2");
    }
}
