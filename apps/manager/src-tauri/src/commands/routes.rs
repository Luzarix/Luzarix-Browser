//! How profiles reach the internet: directly, through a proxy of the list or through the Tor network (their `network`
//! section is read and written back at the same revision), and another address for a running one.

use lb_api::common::selectors::{ProfileAction, ProfileSelector, ProfileTarget};
use lb_api::methods::profiles::change_exit::ProfilesChangeExit;
use lb_api::methods::profiles::get::ProfilesGet;
use lb_api::methods::profiles::update::{ProfileUpdateParams, ProfilesUpdate};
use lb_profile_schema::network::{Network, ProxyId, Route, TorRoute, WebRtcMode};
use serde::Deserialize;
use tauri::{AppHandle, State};

use crate::error::AppResult;
use crate::service::bulk::{self, Outcome};
use crate::service::{ServiceLink, operations};

/// The way the window chose; direct without either.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChosenRoute {
    proxy: Option<ProxyId>,
    tor: Option<TorRoute>,
}

impl ChosenRoute {
    fn route(self) -> Route {
        match self.tor {
            Some(tor) => Route::Tor(tor),
            None => Route::through(self.proxy),
        }
    }
}

/// `network` with another route; WebRTC past the route goes with the direct one only.
fn rerouted(network: Network, route: Route) -> Network {
    let webrtc = match network.webrtc {
        WebRtcMode::Direct if !route.is_direct() => WebRtcMode::Auto,
        kept => kept,
    };
    Network {
        route,
        webrtc,
        ..network
    }
}

/// Gives the profiles a way to the internet; the rest of each profile's `network` section stays. `force` repeats it
/// for profiles of other clients after the user confirmed.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_assign_route(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    route: ChosenRoute,
    force: bool,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let route = route.route();
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| {
        let route = route.clone();
        async move {
            let target = ProfileTarget {
                profile: ProfileSelector(id.clone()),
            };
            let info = link.call::<ProfilesGet>(&target).await?;
            let mut params = update_params(id, info.profile.revision, force);
            params.network = Some(rerouted(info.profile.network, route));
            link.call::<ProfilesUpdate>(&params).await.map(drop)
        }
    })
    .await)
}

/// Gives running profiles that go through Tor another exit in the same country.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_change_exit(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    force: bool,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| async move {
        let params = ProfileAction {
            profile: ProfileSelector(id),
            force,
        };
        link.call::<ProfilesChangeExit>(&params).await.map(drop)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn chosen(json: &str) -> Route {
        serde_json::from_str::<ChosenRoute>(json)
            .expect("a route as the window sends it")
            .route()
    }

    #[test]
    fn a_route_reads_as_the_window_sends_it() {
        assert_eq!(chosen("{}"), Route::Direct);
        let proxy = chosen(r#"{"proxy":"6f1c3e2a-1b2c-4d5e-8f90-0123456789ab"}"#);
        assert!(proxy.proxy().is_some());
        let tor = chosen(r#"{"tor":{"country":"DE"}}"#);
        assert_eq!(
            tor.tor().and_then(|tor| tor.country.clone()).map(|c| c.0),
            Some("DE".into())
        );
    }

    #[test]
    fn webrtc_past_the_route_ends_with_the_direct_route() {
        let direct = Network {
            webrtc: WebRtcMode::Direct,
            ..Network::default()
        };
        let tor = rerouted(direct.clone(), Route::Tor(TorRoute::default()));
        assert_eq!(tor.webrtc, WebRtcMode::Auto);
        assert_eq!(rerouted(direct, Route::Direct).webrtc, WebRtcMode::Direct);
    }
}
