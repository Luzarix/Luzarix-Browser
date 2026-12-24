//! Thumbnails of the running profiles: one small ring delivery (`frames.open`, scaled by the engine, one frame a
//! second at most) of the active page of every profile the grid has on screen, and none for any other.

pub mod commands;
mod picture;

use std::collections::HashMap;

use lb_api::common::geometry::Size;
use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::methods::frames::close::{FramesClose, FramesCloseParams};
use lb_api::methods::frames::open::{FramesId, FramesKind, FramesOpen, FramesOpenParams};
use lb_api::methods::pages::info::PageInfo;
use lb_api::methods::pages::list::PagesList;
use serde::Serialize;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

use crate::service::ServiceLink;

/// The box a thumbnail fits in, device pixels.
const LIMIT: Size = Size {
    width: 384,
    height: 240,
};

/// One open delivery.
#[derive(Debug)]
struct Feed {
    page: String,
    frames: FramesId,
    ring: String,
}

/// The open deliveries by profile id. The lock is held across the calls, so reconciliations never overlap.
#[derive(Debug, Default)]
pub struct Thumbs(Mutex<HashMap<String, Feed>>);

/// What a card shows besides its picture.
#[derive(Debug, Serialize)]
pub struct ThumbInfo {
    id: String,
    title: String,
    url: String,
    /// The delivery the pictures come from; a new one starts its picture count again.
    feed: Option<String>,
}

fn selector(id: &str) -> ProfileSelector {
    ProfileSelector(id.to_string())
}

/// Ends a delivery without waiting for its end: the cards on screen come first.
fn close(link: &ServiceLink, id: &str, feed: Feed) {
    let link = link.clone();
    let params = FramesCloseParams {
        profile: selector(id),
        frames: feed.frames,
    };
    tokio::spawn(async move {
        // A profile that stopped has closed its deliveries itself.
        let _ = link.call::<FramesClose>(&params).await;
    });
}

async fn active_page(link: &ServiceLink, id: &str) -> Option<PageInfo> {
    let params = ProfileTarget {
        profile: selector(id),
    };
    let mut pages = link.call::<PagesList>(&params).await.ok()?.pages;
    let at = pages.iter().position(|page| page.active).unwrap_or(0);
    (at < pages.len()).then(|| pages.swap_remove(at))
}

async fn open(link: &ServiceLink, id: &str, page: &PageInfo) -> Option<Feed> {
    let params = FramesOpenParams {
        profile: selector(id),
        page: Some(page.id.clone()),
        kind: FramesKind::Ring,
        max_fps: Some(1),
        max_size: Some(LIMIT),
    };
    let handle = link.call::<FramesOpen>(&params).await.ok()?;
    Some(Feed {
        page: page.id.0.clone(),
        frames: handle.frames,
        ring: handle.name,
    })
}

/// Keeps exactly the deliveries of `ids` (following each profile's active page) and describes their cards. The
/// profiles are asked at the same time, so a slow one does not hold the others' pictures.
async fn show(
    link: &ServiceLink,
    feeds: &mut HashMap<String, Feed>,
    ids: &[String],
) -> Vec<ThumbInfo> {
    let gone: Vec<String> = feeds
        .keys()
        .filter(|id| !ids.contains(id))
        .cloned()
        .collect();
    for id in gone {
        if let Some(feed) = feeds.remove(&id) {
            close(link, &id, feed);
        }
    }
    let mut asked = JoinSet::new();
    for (at, id) in ids.iter().enumerate() {
        let (link, id, feed) = (link.clone(), id.clone(), feeds.remove(id));
        asked.spawn(async move { (at, follow(&link, id, feed).await) });
    }
    let mut cards = Vec::with_capacity(ids.len());
    while let Some(joined) = asked.join_next().await {
        let Ok((at, (card, feed))) = joined else {
            continue;
        };
        if let Some(feed) = feed {
            feeds.insert(card.id.clone(), feed);
        }
        cards.push((at, card));
    }
    cards.sort_by_key(|(at, _)| *at);
    cards.into_iter().map(|(_, card)| card).collect()
}

/// The card of profile `id` and its delivery: `feed` while the active page is the same, else a new one.
async fn follow(link: &ServiceLink, id: String, feed: Option<Feed>) -> (ThumbInfo, Option<Feed>) {
    let page = active_page(link, &id).await;
    let wanted = page.as_ref().map(|page| page.id.0.as_str());
    let feed = if feed.as_ref().map(|feed| feed.page.as_str()) == wanted {
        feed
    } else {
        if let Some(feed) = feed {
            close(link, &id, feed);
        }
        match &page {
            Some(page) => open(link, &id, page).await,
            None => None,
        }
    };
    let (title, url) = page.map_or_else(Default::default, |page| (page.title, page.url));
    let card = ThumbInfo {
        id,
        title,
        url,
        feed: feed.as_ref().map(|feed| feed.frames.0.clone()),
    };
    (card, feed)
}
