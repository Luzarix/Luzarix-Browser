//! `tracer.snapshot` and `tracer.diff`. The engine answers with a page model; the text forms and the changes since a
//! model a client has are made here, out of models alone.

use std::sync::Arc;

use lb_api::ErrorKind;
use lb_api::common::selectors::{PageId, ProfileSelector, ProfileTarget};
use lb_api::methods::pages::list::PagesList;
use lb_api::methods::tracer::diff::{DiffParams, DiffResult};
use lb_api::methods::tracer::snapshot::{
    SnapshotFormat, SnapshotParams, SnapshotResult, SnapshotScope, TracerSnapshot,
};
use lb_profile_schema::ProfileId;
use lb_tracer_model::{PageModel, compare, reading, text_form};

use super::forward::call;
use super::marks;
use crate::errors::{ApiResult, error, from_store};
use crate::runtime::page_models::Given;
use crate::service::Service;

pub(super) async fn snapshot(
    service: Arc<Service>,
    mut params: SnapshotParams,
) -> ApiResult<SnapshotResult> {
    let format = std::mem::replace(&mut params.format, SnapshotFormat::Json);
    let marked = std::mem::take(&mut params.marks);
    let scope = params.scope;
    let profile = params.profile.clone();
    let page = page(&service, &profile, params.page.take()).await?;
    params.page = Some(page.clone());
    let (mut result, model) = take(&service, params).await?;
    if marked {
        result.marks = Some(marks::picture(&service, profile, Some(page), &model).await?);
    }
    if format == SnapshotFormat::Json {
        result.model = Some(Arc::unwrap_or_clone(model));
        return Ok(result);
    }
    result.text = Some(match scope {
        SnapshotScope::Text => reading::format(&model),
        SnapshotScope::Interactive | SnapshotScope::Full => text_form::format(&model),
    });
    Ok(result)
}

pub(super) async fn diff(service: Arc<Service>, params: DiffParams) -> ApiResult<DiffResult> {
    let id = profile(&service, &params.profile)?;
    let page = page(&service, &params.profile, params.page).await?;
    let given = service.page_models.find(&id, &page, params.since);
    let again = match &given {
        Some(given) => given.params.clone(),
        None => fresh(params.profile, page),
    };
    let (result, model) = take(&service, again).await?;
    let diff = match given {
        Some(given) => compare::between(&given.model, &model),
        None => compare::reset(params.since, result.revision),
    };
    Ok(DiffResult {
        revision: result.revision,
        diff,
    })
}

/// A new model, kept for a later `tracer.diff`; the result still lacks it.
async fn take(
    service: &Service,
    mut params: SnapshotParams,
) -> ApiResult<(SnapshotResult, Arc<PageModel>)> {
    let id = profile(service, &params.profile)?;
    let page = page(service, &params.profile, params.page.take()).await?;
    params.page = Some(page.clone());
    let mut result = call::<TracerSnapshot>(service, &params).await?;
    let model = result
        .model
        .take()
        .ok_or_else(|| error(ErrorKind::InternalError, "the engine gave no page model"))?;
    let model = Arc::new(model);
    let given = Given {
        page,
        params,
        model: model.clone(),
    };
    service.page_models.keep(&id, given);
    Ok((result, model))
}

fn profile(service: &Service, selector: &ProfileSelector) -> ApiResult<ProfileId> {
    service.profiles.resolve(&selector.0).map_err(from_store)
}

/// `named`, or the page that is active now.
async fn page(
    service: &Service,
    profile: &ProfileSelector,
    named: Option<PageId>,
) -> ApiResult<PageId> {
    if let Some(page) = named {
        return Ok(page);
    }
    let target = ProfileTarget {
        profile: profile.clone(),
    };
    let list = call::<PagesList>(service, &target).await?;
    let active = list.pages.into_iter().find(|page| page.active);
    active
        .map(|page| page.id)
        .ok_or_else(|| error(ErrorKind::NotFound, "no such page"))
}

fn fresh(profile: ProfileSelector, page: PageId) -> SnapshotParams {
    SnapshotParams {
        profile,
        page: Some(page),
        scope: SnapshotScope::default(),
        root: None,
        format: SnapshotFormat::Json,
        marks: false,
        max_nodes: None,
    }
}
