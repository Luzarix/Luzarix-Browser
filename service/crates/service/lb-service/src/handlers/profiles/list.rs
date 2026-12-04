//! `profiles.list`.

use std::sync::Arc;

use lb_api::common::paging::{Cursor, DEFAULT_LIMIT, MAX_LIMIT};
use lb_api::methods::profiles::list::ProfilesList;
use lb_api::methods::profiles::list::{ProfileList, ProfileListParams};
use lb_server::{CallContext, MethodTable};
use lb_store::profiles::index::ListQuery;

use crate::convert::summary;

use crate::errors::ApiResult;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<ProfilesList, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: ProfileListParams,
) -> ApiResult<ProfileList> {
    let _ = context;
    let ids = params
        .status
        .map(|status| service.profiles_with_status(status));
    let query = ListQuery {
        ids,
        labels: params.labels,
        folder: params.folder,
        tags: params.tags,
        search: params.search,
        after: params.after.map(|cursor| cursor.0),
        limit: params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT) as usize,
    };
    let page = service.profiles.list(&query);
    Ok(ProfileList {
        profiles: page.rows.iter().map(|row| summary(service, row)).collect(),
        total: page.total as u64,
        next: page.next.map(Cursor),
    })
}
