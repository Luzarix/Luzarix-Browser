//! `tor.*`: the connection to the Tor network and the countries it can be left in.

use std::sync::Arc;

use lb_api::methods::tor::countries::TorCountries;
use lb_api::methods::tor::status::TorStatus;
use lb_server::MethodTable;

use crate::service::Service;

pub(super) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let of = service.clone();
    table.register::<TorStatus, _, _>(move |_context, _params| {
        let state = of.tor.state();
        async move { Ok(state) }
    });
    let of = service.clone();
    table.register::<TorCountries, _, _>(move |_context, _params| {
        let countries = of.tor.countries();
        async move { Ok(countries) }
    });
}
