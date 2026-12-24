//! Proxies: the list, adding one or many, checks (many at once, with progress), a new IP for a rotating proxy, delete,
//! and assigning a proxy to profiles (their `network` section is read and written back at the same revision).

use lb_api::common::selectors::{ProfileSelector, ProfileTarget};
use lb_api::methods::profiles::get::ProfilesGet;
use lb_api::methods::profiles::update::{ProfileUpdateParams, ProfilesUpdate};
use lb_api::methods::proxies::add::{ProxiesAdd, ProxyAddParams};
use lb_api::methods::proxies::check::{ProxiesCheck, ProxyCheckParams};
use lb_api::methods::proxies::delete::{ProxiesDelete, ProxyDeleteParams};
use lb_api::methods::proxies::import::{ProxiesImport, ProxyImportParams, ProxyImportResult};
use lb_api::methods::proxies::info::{ProxyCheck, ProxyInfo, ProxyUrl};
use lb_api::methods::proxies::rotate::{ProxiesRotate, ProxyRotateParams};
use lb_api::methods::proxies::update::{ProxiesUpdate, ProxyUpdateParams};
use lb_profile_schema::network::ProxyId;
use tauri::{AppHandle, State};

use crate::error::{AppError, AppResult};
use crate::service::bulk::{self, Outcome};
use crate::service::{ServiceLink, listing, operations};

/// Every proxy of the list (the profile table shows each profile's proxy as a chip).
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_all(link: State<'_, ServiceLink>) -> AppResult<Vec<ProxyInfo>> {
    listing::proxies(&link).await
}

/// Adds one proxy (`protocol://[user:pass@]host:port`) with its name, tags and rotation link.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_add(
    link: State<'_, ServiceLink>,
    params: ProxyAddParams,
) -> AppResult<ProxyInfo> {
    link.call::<ProxiesAdd>(&params).await
}

/// Adds one proxy per line; the rejected lines come back with their numbers and reasons.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_import(
    link: State<'_, ServiceLink>,
    params: ProxyImportParams,
) -> AppResult<ProxyImportResult> {
    link.call::<ProxiesImport>(&params).await
}

/// Gives a proxy a name and tags.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_label(
    link: State<'_, ServiceLink>,
    id: String,
    name: String,
    tags: Vec<String>,
) -> AppResult<ProxyInfo> {
    let params = ProxyUpdateParams {
        proxy: proxy_id(&id)?,
        url: None,
        name: Some(name.trim().to_string()),
        tags: Some(tags),
        rotate_url: None,
    };
    link.call::<ProxiesUpdate>(&params).await
}

/// Checks the proxies (a failed check is a result, not an error: `ok` false with the reason); `service` tells the
/// exit IP instead of the ones of the settings.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_check(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    service: Option<String>,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| {
        let service = service.clone();
        async move {
            let params = ProxyCheckParams {
                proxy: Some(proxy_id(&id)?),
                url: None,
                service,
            };
            link.call::<ProxiesCheck>(&params).await.map(drop)
        }
    })
    .await)
}

/// Checks a proxy that is not in the list (yet).
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_check_url(
    link: State<'_, ServiceLink>,
    url: String,
    service: Option<String>,
) -> AppResult<ProxyCheck> {
    let params = ProxyCheckParams {
        proxy: None,
        url: Some(ProxyUrl(url)),
        service,
    };
    link.call::<ProxiesCheck>(&params).await
}

/// A new exit IP for a proxy with a rotation link, checked again.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_rotate(link: State<'_, ServiceLink>, id: String) -> AppResult<ProxyCheck> {
    let params = ProxyRotateParams {
        proxy: proxy_id(&id)?,
    };
    link.call::<ProxiesRotate>(&params).await
}

/// Deletes the proxies; `detach` first takes each one off the profiles that use it.
#[tauri::command(rename_all = "snake_case")]
pub async fn proxies_delete(
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    detach: bool,
) -> AppResult<Vec<Outcome>> {
    Ok(bulk::each(
        &link,
        ids,
        bulk::Watch::quiet(),
        move |link, id| async move {
            let params = ProxyDeleteParams {
                proxy: proxy_id(&id)?,
                detach,
            };
            link.call::<ProxiesDelete>(&params).await.map(drop)
        },
    )
    .await)
}

/// Gives the profiles `proxy` (none: no proxy); the rest of each profile's `network` section stays. `force` repeats
/// it for profiles of other clients after the user confirmed.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_assign_proxy(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    proxy: Option<String>,
    force: bool,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let proxy = proxy.as_deref().map(proxy_id).transpose()?;
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| async move {
        let target = ProfileTarget {
            profile: ProfileSelector(id.clone()),
        };
        let info = link.call::<ProfilesGet>(&target).await?;
        let mut network = info.profile.network;
        network.proxy = proxy;
        let mut params = update_params(id, info.profile.revision, force);
        params.network = Some(network);
        link.call::<ProfilesUpdate>(&params).await.map(drop)
    })
    .await)
}

fn update_params(id: String, revision: u64, force: bool) -> ProfileUpdateParams {
    ProfileUpdateParams {
        profile: ProfileSelector(id),
        force,
        if_revision: Some(revision),
        meta: None,
        device: None,
        locale: None,
        network: None,
        noise: None,
        behavior: None,
        start: None,
        automation: None,
        diagnostics: None,
        locks: None,
    }
}

/// A proxy id as the window sends it (the UUID of the list).
fn proxy_id(id: &str) -> AppResult<ProxyId> {
    serde_json::from_value(serde_json::Value::String(id.to_owned())).map_err(|_| AppError {
        kind: "invalid_params".into(),
        message: format!("not a proxy id: {id}"),
        detail: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_ids_are_uuids() {
        assert!(proxy_id("6f1c3e2a-1b2c-4d5e-8f90-0123456789ab").is_ok());
        assert_eq!(
            proxy_id("socks5://x").map_err(|e| e.kind),
            Err("invalid_params".into())
        );
    }

    #[test]
    fn an_import_reads_as_the_window_sends_it() {
        let params: ProxyImportParams = serde_json::from_str(
            r#"{"text":"1.2.3.4:1080\nsocks5://u:p@5.6.7.8:1080","default_protocol":"socks5","tags":[]}"#,
        )
        .expect("import params");
        assert_eq!(params.text.lines().count(), 2);
    }
}
