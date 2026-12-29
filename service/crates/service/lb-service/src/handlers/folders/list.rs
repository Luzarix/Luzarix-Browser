//! `folders.list`.

use std::sync::Arc;

use lb_api::methods::folders::list::{FolderList, FoldersList};
use lb_server::MethodTable;

use crate::folders::infos;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FoldersList, _, _>(move |_context, _params| {
        let folders = infos(&service);
        async move { Ok(FolderList { folders }) }
    });
}
