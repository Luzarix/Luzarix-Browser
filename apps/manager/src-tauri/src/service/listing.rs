//! Whole lists: the service pages profiles and proxies (`docs/reference/api.md`, «Paged lists»); the window keeps them all and
//! filters them itself, so it reads every page at once.

use lb_api::common::paging::MAX_LIMIT;
use lb_api::methods::profiles::info::ProfileSummary;
use lb_api::methods::profiles::list::{ProfileListParams, ProfilesList};
use lb_api::methods::proxies::info::ProxyInfo;
use lb_api::methods::proxies::list::{ProxiesList, ProxyListParams};

use super::ServiceLink;
use crate::error::AppResult;

/// Every profile, ordered by name.
pub async fn profiles(link: &ServiceLink) -> AppResult<Vec<ProfileSummary>> {
    let mut params = ProfileListParams {
        limit: Some(MAX_LIMIT),
        ..ProfileListParams::default()
    };
    let mut rows = Vec::new();
    loop {
        let page = link.call::<ProfilesList>(&params).await?;
        rows.extend(page.profiles);
        match page.next {
            Some(next) => params.after = Some(next),
            None => return Ok(rows),
        }
    }
}

/// Every proxy of the list.
pub async fn proxies(link: &ServiceLink) -> AppResult<Vec<ProxyInfo>> {
    let mut params = ProxyListParams {
        limit: Some(MAX_LIMIT),
        ..ProxyListParams::default()
    };
    let mut rows = Vec::new();
    loop {
        let page = link.call::<ProxiesList>(&params).await?;
        rows.extend(page.proxies);
        match page.next {
            Some(next) => params.after = Some(next),
            None => return Ok(rows),
        }
    }
}
