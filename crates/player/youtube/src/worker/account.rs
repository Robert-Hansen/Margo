//! Signing in and out, renewing the login, and the channels of an account.
use super::*;
use crate::{Unverified, Verified, verify};
use margo_player_engine::{id, language, t};

const EXPIRED: &str = id!("player-expired");
const CHECK: Duration = Duration::from_secs(600);

/// How many times the saved login is tried without an answer that settles it.
const TRIES: u32 = 8;

type Answer = Result<Box<Verified>, Unverified>;

/// Who is signed in, and what happens with the login.
pub struct Access {
    pub account: Option<Verified>,
    /// Counts changes of the account. Answers from before the last one are ignored.
    pub epoch: u64,
    /// A sign-in window is open, or a login is about to be used.
    pub signing: bool,
    renewing: bool,
    /// The person knows that the renewed login could not be saved.
    unsaved: bool,
    /// Set when only the user can sign in again.
    pub expired: bool,
    /// After a renewal without an answer, wait before the next one.
    rest: Option<Instant>,
    tries: u32,
    checked: Instant,
}

impl Access {
    pub fn new() -> Self {
        Self {
            account: None,
            epoch: 0,
            signing: false,
            renewing: false,
            unsaved: false,
            expired: false,
            rest: None,
            tries: 0,
            checked: Instant::now(),
        }
    }
}

/// Seconds to wait before signing in again without a connection.
fn patience(tries: u32) -> Duration {
    Duration::from_secs((3u64 << tries.min(4)).min(30))
}

impl Worker {
    /// Use the login of the last time.
    pub fn sign_in_again(&mut self) -> io::Result<()> {
        match self.vault.load() {
            Ok(Some(saved)) => {
                login::sweep(login::Session::read(&saved).profile.as_deref());
                self.sign_in(saved, Duration::ZERO)
            }
            Ok(None) => {
                login::sweep(None);
                if let Some(event) = self.resume.open("guest") {
                    self.tell(event)?;
                }
            }
            Err(()) => self.notice(t!("player-no-session"))?,
        }
        Ok(())
    }

    fn sign_in(&self, saved: String, wait: Duration) {
        let tx = self.queue.clone();
        self.svc.rt.spawn(async move {
            tokio::time::sleep(wait).await;
            let _ = tx.send(Message::Restored(
                verify(login::Session::read(&saved), false)
                    .await
                    .map(|v| Box::new(Message::Verified(Box::new(v)))),
            ));
        });
    }

    /// Try the saved login again after a while, which also waits for the network.
    fn retry(&mut self) {
        if let Ok(Some(saved)) = self.vault.load() {
            self.sign_in(saved, patience(self.access.tries));
            self.access.tries += 1;
        }
    }

    pub fn failed(&mut self, reason: &'static str) -> io::Result<()> {
        self.access.signing = false;
        self.notice(language::text(reason))
    }

    pub fn verify(&self, session: login::Session, output: Sender<Answer>) {
        self.svc.rt.spawn(async move {
            let _ = output.send(verify(session, true).await.map(Box::new));
        });
    }

    pub fn restored(&mut self, result: Result<Box<Message>, Unverified>) -> io::Result<()> {
        if self.access.epoch != 0 || self.access.account.is_some() {
            return Ok(());
        }
        match result {
            Ok(verified) if !self.access.signing => {
                self.access.signing = true;
                let _ = self.queue.send(*verified);
            }
            Err(Unverified::Refused) if !self.access.signing => {
                // Usual after a break. The browser profile brings it up to date.
                let saved = self.vault.load().ok().flatten();
                let session = saved.map(|s| login::Session::read(&s));
                match session.filter(|s| s.profile.as_ref().is_some_and(|p| p.is_dir())) {
                    Some(session) if self.access.tries < TRIES => {
                        if !std::mem::replace(&mut self.access.renewing, true) {
                            (self.ask)(Request::Renew(self.access.epoch, session));
                        }
                    }
                    _ => self.notice(t!("player-signed-out"))?,
                }
            }
            // Keep trying: the computer may be ahead of its network, or someone
            // may close the sign-in window that is open now.
            _ => {
                if self.access.tries == 0 && !self.access.signing {
                    self.notice(t!("player-offline"))?;
                }
                self.retry()
            }
        }
        Ok(())
    }

    /// YouTube no longer accepts the login. Everyone who waits for a new one gets an answer.
    pub fn lapsed(&mut self) -> io::Result<()> {
        let Some(login) = self.svc.session.clone() else {
            return Ok(());
        };
        if self.access.renewing {
            return Ok(());
        }
        let session = login.session();
        if session.profile.as_ref().is_none_or(|p| !p.is_dir()) && !self.access.expired {
            self.access.expired = true;
            self.notice(language::text(EXPIRED))?;
        }
        let resting = self.access.rest.is_some_and(|at| Instant::now() < at);
        if self.access.expired || resting {
            login.settle(None);
        } else {
            self.access.renewing = true;
            (self.ask)(Request::Renew(self.access.epoch, session));
        }
        Ok(())
    }

    pub fn renewed(&mut self, epoch: u64, result: Answer) -> io::Result<()> {
        self.access.renewing = false;
        // The user signed in, signed out or changed channels meanwhile.
        if epoch != self.access.epoch {
            return Ok(());
        }
        let Some(now) = &mut self.access.account else {
            // Not signed in yet.
            match result {
                Ok(mut user) if !self.access.signing => {
                    user.save = false;
                    self.access.signing = true;
                    let login = user.session.write();
                    let _ = self.queue.send(Message::Verified(user));
                    self.keep(&login)?
                }
                Err(Unverified::Offline) => self.retry(),
                Err(Unverified::Refused) if !self.access.signing => {
                    self.notice(t!("player-signed-out"))?
                }
                _ => {}
            }
            return Ok(());
        };
        let login = self.svc.session.as_ref();
        match result {
            Ok(user) if user.owner() == now.owner() => {
                self.access.rest = None;
                let text = user.session.write();
                now.session = user.session.clone();
                if let Some(login) = login {
                    login.settle(Some((user.client, user.session)))
                }
                self.keep(&text)?
            }
            Err(Unverified::Offline) => {
                self.access.rest = Some(Instant::now() + Duration::from_secs(60));
                if let Some(login) = login {
                    login.settle(None)
                }
            }
            _ => {
                self.access.expired = true;
                if let Some(login) = login {
                    login.settle(None)
                }
                self.notice(language::text(EXPIRED))?;
            }
        }
        Ok(())
    }

    /// Saves a renewed login. If that fails, music plays on, but the next start may need a new
    /// sign-in. Saying so once is enough.
    fn keep(&mut self, login: &str) -> io::Result<()> {
        let failed = self.vault.save(login).is_err();
        if failed && !std::mem::replace(&mut self.access.unsaved, failed) {
            self.notice(t!("player-not-remembered"))?
        }
        self.access.unsaved = failed;
        Ok(())
    }

    /// From now on requests come from this account.
    fn become_user(&mut self, user: Verified) {
        self.svc.session = Some(api::Login::new(
            user.client.clone(),
            user.session.clone(),
            self.queue.clone(),
        ));
        self.access.account = Some(user);
    }

    pub fn verified(&mut self, user: Verified) -> io::Result<()> {
        if !self.access.signing {
            return Ok(());
        }
        self.access.signing = false;
        if user.save {
            self.access.epoch += 1;
        }
        self.access.expired = false;
        self.access.rest = None;
        self.access.checked = Instant::now();
        self.tell(json!({"account":true}))?;
        if let Some(event) = self.resume.open(&user.owner()) {
            self.tell(event)?;
        }
        if user.save && self.vault.save(&user.session.write()).is_err() {
            let _ = self.vault.clear();
            self.notice(t!("player-not-remembered"))?;
        }
        self.become_user(user);
        Ok(())
    }

    pub fn switched(&mut self, epoch: u64, user: Option<Box<Verified>>) -> io::Result<()> {
        if epoch != self.access.epoch {
            return Ok(());
        }
        let Some(user) = user else {
            return self.tell(json!({"switched":false}));
        };
        self.stop();
        self.access.epoch += 1;
        self.resume.forget();
        self.resume.open(&user.owner());
        let saved = self.vault.save(&user.session.write()).is_ok();
        self.become_user(*user);
        self.tell(json!({"switched":true}))?;
        if !saved {
            self.notice(t!("player-channel-not-saved"))?;
        }
        Ok(())
    }

    pub fn log_in(&mut self) {
        if !self.access.signing && self.svc.session.is_none() {
            self.access.signing = true;
            (self.ask)(Request::Open);
        }
    }

    pub fn log_out(&mut self) -> io::Result<()> {
        self.access.signing = false;
        self.stop();
        self.access.epoch += 1;
        self.svc.session = None;
        let saved = self.vault.load().ok().flatten();
        let profile = self
            .access
            .account
            .take()
            .map(|a| a.session)
            .or(saved.map(|s| login::Session::read(&s)))
            .and_then(|s| s.profile);
        (self.ask)(Request::Forget(profile));
        self.resume.forget();
        self.tell(json!({"account":false}))?;
        if self.vault.clear().is_err() {
            self.notice(t!("player-session-not-deleted"))?;
        }
        Ok(())
    }

    pub fn channels(&self) {
        let account = self.access.account.as_ref();
        let own = account.map(
            |a| json!([{"active":true,"name":a.name,"handle":a.handle,"page":a.session.page}]),
        );
        let page = account.and_then(|a| a.session.page.clone());
        let (output, service, epoch) = (self.queue.clone(), self.svc.clone(), self.access.epoch);
        self.svc.rt.spawn_blocking(move || {
            let mut all = service.channels();
            // The choice made here is what requests use.
            for c in &mut all {
                c["active"] = json!(c["page"].as_str() == page.as_deref());
            }
            let list = if all.iter().any(|c| c["active"] == true) {
                json!(all)
            } else {
                own.unwrap_or_else(|| json!([]))
            };
            let _ = output.send(Message::Event(
                epoch,
                json!({"channels":list,"channel_epoch":epoch}),
            ));
        });
    }

    pub fn switch_channel(&self, m: &Value) {
        let (output, service, epoch) = (self.queue.clone(), self.svc.clone(), self.access.epoch);
        let current = m["epoch"].as_u64() == Some(epoch);
        let page = m["page"].as_str().map(str::to_owned);
        self.svc.rt.spawn_blocking(move || {
            let user = service.session.as_ref().filter(|_| current);
            let result = user.and_then(|login| {
                // The other channel uses the same login, so it has to work.
                service.check();
                let session = login::Session {
                    page,
                    ..login.session()
                };
                service.rt.block_on(verify(session, true)).ok()
            });
            let _ = output.send(Message::Switched(epoch, result.map(Box::new)));
        });
    }

    /// Notice a lapsed login before the user runs into it.
    pub fn check_login(&mut self) {
        let access = &mut self.access;
        if access.account.is_some() && !access.expired && access.checked.elapsed() >= CHECK {
            access.checked = Instant::now();
            let service = self.svc.clone();
            self.svc.rt.spawn_blocking(move || service.check());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn waits_longer_after_each_try() {
        let waits: Vec<_> = (0..6).map(|n| super::patience(n).as_secs()).collect();
        assert_eq!(waits, [3, 6, 12, 24, 30, 30]);
    }
}
