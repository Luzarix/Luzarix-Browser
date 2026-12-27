//! The names of a route: every question goes through the route's way out to the public resolver, over one lasting
//! connection (`line`), and its answer is kept as long as it says (`message`) — as the name server of a home router
//! does. Questions asked at the same time are asked once. A question whose connection ends is asked again on another
//! one: proxies refuse now and then, and a name that is not found breaks the page. A name whose own servers are slow is
//! asked again on the same one.
//!
//! Chrome does not ask for the IPv6 addresses of names on a computer that has no IPv6; ungoogled-chromium, which does not
//! look, always asks. A site can tell by its own name server, so behind a way without IPv6 these questions are answered
//! here ("none") and never leave. Neither do names of the home network (`home`).

pub(crate) mod home;
mod line;
pub(crate) mod message;

use std::collections::HashMap;
use std::io;
use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use lb_upstream::dns_wire::{RecordType, answer, query};
use lb_upstream::{Upstream, UpstreamError, UpstreamResult};
use tokio::sync::OnceCell;

use crate::kill_switch::Cut;
use crate::resolver::Resolver;
use crate::route::{Route, Way};
use line::Line;
use message::{aged, asks_ipv6, host, lasts, no_such_name, none, numbered, question};

/// On how many connections a question is asked before it counts as unanswered.
const TRIES: usize = 4;
/// Questions kept at most.
const KEPT: usize = 4096;

/// An answer and when it came; empty while the question is being asked.
type Answer = Arc<OnceCell<(Instant, Vec<u8>)>>;

/// What is known through one way out; another way starts from nothing.
#[derive(Debug)]
struct Known {
    way: Arc<dyn Upstream>,
    line: tokio::sync::Mutex<Option<Line>>,
    /// How many connections could not be opened.
    refused: AtomicUsize,
    answers: Mutex<HashMap<Vec<u8>, Answer>>,
}

impl Known {
    fn through(way: Arc<dyn Upstream>) -> Known {
        Known {
            way,
            line: tokio::sync::Mutex::new(None),
            refused: AtomicUsize::new(0),
            answers: Mutex::default(),
        }
    }

    /// The connection, opened when there is none. Of the questions waiting for it only one opens it: when it fails, it
    /// failed for all of them.
    async fn line(&self, resolver: &Arc<Resolver>, cut: &Cut) -> io::Result<Line> {
        let before = self.refused.load(Ordering::Acquire);
        let mut open = self.line.lock().await;
        if let Some(line) = open.as_ref().filter(|line| !line.is_over()) {
            return Ok(line.clone());
        }
        if self.refused.load(Ordering::Acquire) != before {
            return Err(io::ErrorKind::ConnectionRefused.into());
        }
        let opened = Line::open(&self.way, resolver, cut).await;
        match &opened {
            Ok(line) => *open = Some(line.clone()),
            Err(_) => {
                self.refused.fetch_add(1, Ordering::AcqRel);
            }
        }
        opened
    }

    /// Gives up a connection that did not answer.
    async fn leave(&self, line: &Line) {
        let mut open = self.line.lock().await;
        if open.as_ref().is_some_and(|now| now.is(line)) {
            *open = None;
        }
    }

    /// The place of the answer to `question`: the kept one while it lasts, or an empty one to be filled.
    fn answer(&self, question: Vec<u8>) -> Answer {
        let lasting = |answer: &Answer| {
            answer
                .get()
                .is_none_or(|(came, message)| lasts(message).is_some_and(|d| came.elapsed() < d))
        };
        let mut answers = self.answers.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(answer) = answers.get(&question).filter(|answer| lasting(answer)) {
            return answer.clone();
        }
        if answers.len() >= KEPT {
            answers.retain(|_, answer| lasting(answer));
        }
        if answers.len() >= KEPT {
            answers.clear();
        }
        let answer = Answer::default();
        answers.insert(question, answer.clone());
        answer
    }
}

/// The names of one route.
#[derive(Debug)]
pub(crate) struct Names {
    resolver: Arc<Resolver>,
    known: Mutex<Option<Arc<Known>>>,
}

impl Names {
    /// Names answered by `resolver`.
    pub(crate) fn of(resolver: Arc<Resolver>) -> Names {
        Names {
            resolver,
            known: Mutex::default(),
        }
    }

    /// What is known through the way `route` has now.
    fn known(&self, route: &Route) -> io::Result<Arc<Known>> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let way = match route.way() {
            Way::Upstream(way) => way,
            Way::Blocked(why) => {
                *known = None;
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, why));
            }
        };
        Ok(match known.as_ref() {
            Some(known) if Arc::ptr_eq(&known.way, &way) => known.clone(),
            _ => known.insert(Arc::new(Known::through(way))).clone(),
        })
    }

    /// The answer to `query`, a DNS message, through the way of `route`, whose names these are.
    pub(crate) async fn ask(&self, route: &Route, query: &[u8]) -> io::Result<Vec<u8>> {
        let known = self.known(route)?;
        if host(query).is_some_and(|name| home::is_of_home(&name)) {
            home::search().await;
            return Ok(no_such_name(query));
        }
        if asks_ipv6(query) && !known.way.carries_ipv6() {
            return Ok(none(query));
        }
        let answer = known.answer(question(query));
        let (came, message) = answer
            .get_or_try_init(|| async {
                let message = self.fetch(route, query).await?;
                Ok::<_, io::Error>((Instant::now(), message))
            })
            .await?;
        Ok(numbered(aged(message.clone(), came.elapsed()), query))
    }

    async fn fetch(&self, route: &Route, query: &[u8]) -> io::Result<Vec<u8>> {
        let mut last = io::ErrorKind::NotConnected.into();
        for _ in 0..TRIES {
            // The watch is older than the look at the way: a way that changes in between cuts the connection.
            let cut = route.switch.watch();
            let known = self.known(route)?;
            let line = match known.line(&self.resolver, &cut).await {
                Ok(line) => line,
                // Only another way is worth another try: opening had several of its own.
                Err(error) if Arc::ptr_eq(&known, &self.known(route)?) => {
                    last = error;
                    break;
                }
                Err(_) => continue,
            };
            let asked = Instant::now();
            match line.ask(&self.resolver, query).await {
                Ok(message) => return Ok(message),
                Err(error) => {
                    // Every other name would wait for a new connection, and through a proxy that takes seconds.
                    if !line.is_fine(&error, asked) {
                        known.leave(&line).await;
                    }
                    last = error;
                }
            }
        }
        tracing::debug!(route = %route.label, "a name was not answered: {last}");
        Err(last)
    }

    /// The addresses of `host`: the IPv4 ones, or else the IPv6 ones.
    pub(crate) async fn addresses(&self, route: &Route, host: &str) -> UpstreamResult<Vec<IpAddr>> {
        if home::is_of_home(host) {
            home::search().await;
            return Err(UpstreamError::Resolve(format!("{host}: not found at home")));
        }
        for kind in [RecordType::A, RecordType::Aaaa] {
            let question = query(host, kind)
                .map_err(|_| UpstreamError::Resolve(format!("not a host name: {host:?}")))?;
            let message = self
                .ask(route, &question)
                .await
                .map_err(|e| UpstreamError::Resolve(format!("{host}: {e}")))?;
            if let Ok(found) = answer(&message, kind)
                && !found.addresses.is_empty()
            {
                return Ok(found.addresses);
            }
        }
        Err(UpstreamError::Resolve(format!("{host}: no addresses")))
    }
}
