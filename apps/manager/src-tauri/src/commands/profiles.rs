//! Profiles: the whole list and the actions of the profile table. Every action takes a list of ids and reports an
//! outcome per profile; `force` / `confirm_errors` repeat an action the user confirmed after a `force_required` or
//! `validation_failed` outcome. `operation` names an action the window follows (progress, cancel).

use std::collections::HashMap;
use std::sync::Arc;

use lb_api::common::selectors::{ProfileAction, ProfileSelector};
use lb_api::methods::profiles::clone::{ProfileCloneParams, ProfilesClone};
use lb_api::methods::profiles::create::ProfilesCreate;
use lb_api::methods::profiles::delete::ProfilesDelete;
use lb_api::methods::profiles::info::ProfileSummary;
use lb_api::methods::profiles::start::{ProfileStartParams, ProfilesStart};
use lb_api::methods::profiles::stop::{ProfileStopParams, ProfilesStop};
use lb_profile_schema::profile::ProfileName;
use lb_profile_schema::start::WindowMode;
use tauri::{AppHandle, State};

use super::profile_edit::{self, Draft};
use crate::error::AppResult;
use crate::service::bulk::{self, Outcome};
use crate::service::{ServiceLink, listing, operations};

/// Every profile, ordered by name.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_all(link: State<'_, ServiceLink>) -> AppResult<Vec<ProfileSummary>> {
    listing::profiles(&link).await
}

/// Creates one profile per name of `draft`; the outcomes carry the names.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_create(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    draft: Draft,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let prepared: HashMap<_, _> = draft
        .names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            (
                name.clone(),
                profile_edit::create_params(index, name.clone(), &draft),
            )
        })
        .collect();
    let prepared = Arc::new(prepared);
    let watch = operations::watch(&app, operation, draft.names.len());
    Ok(bulk::each(&link, draft.names, watch, move |link, name| {
        let params = prepared.get(&name).cloned();
        async move {
            match params {
                Some(params) => link.call::<ProfilesCreate>(&params).await.map(drop),
                None => Ok(()),
            }
        }
    })
    .await)
}

/// Starts the profiles (each returns once `starting`; `profile.state` events follow). `window_mode` overrides the
/// profiles' own setting for this run.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_start(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    confirm_errors: bool,
    window_mode: Option<WindowMode>,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| async move {
        let params = ProfileStartParams {
            profile: ProfileSelector(id),
            window_mode,
            engine: None,
            confirm_errors,
        };
        link.call::<ProfilesStart>(&params).await.map(drop)
    })
    .await)
}

/// Stops the profiles cleanly (each returns once `stopped`).
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_stop(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    force: bool,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| async move {
        let params = ProfileStopParams {
            profile: ProfileSelector(id),
            force,
            timeout_ms: None,
        };
        link.call::<ProfilesStop>(&params).await.map(drop)
    })
    .await)
}

/// Deletes the profiles and their data (running ones are stopped first).
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_delete(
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
        link.call::<ProfilesDelete>(&params).await.map(drop)
    })
    .await)
}

/// Moves the profiles to `folder` (absent: the root).
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_move(
    app: AppHandle,
    link: State<'_, ServiceLink>,
    ids: Vec<String>,
    folder: Option<String>,
    force: bool,
    operation: Option<String>,
) -> AppResult<Vec<Outcome>> {
    let watch = operations::watch(&app, operation, ids.len());
    Ok(bulk::each(&link, ids, watch, move |link, id| {
        let folder = folder.clone();
        async move { profile_edit::move_to(&link, id, folder, force).await }
    })
    .await)
}

/// Copies a stopped profile (settings and model, no site data) under `name`.
#[tauri::command(rename_all = "snake_case")]
pub async fn profiles_clone(
    link: State<'_, ServiceLink>,
    id: String,
    name: String,
) -> AppResult<()> {
    let params = ProfileCloneParams {
        profile: ProfileSelector(id),
        name: ProfileName(name),
        copy_data: false,
        fresh_fingerprint: false,
    };
    link.call::<ProfilesClone>(&params).await.map(drop)
}
