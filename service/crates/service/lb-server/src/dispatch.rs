//! The method table: wire name → handler with typed params and result.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use lb_api::ErrorObject;
use lb_rpc::{Method, RequestId};
use serde_json::Value;

use crate::errors::{internal, invalid_params, method_not_found};

/// What a handler knows about the call.
#[derive(Debug, Clone)]
pub struct CallContext {
    /// Client name from `session.hello` (`lbctl/0.1.0`).
    pub client: String,
    /// Connection number, unique while the server runs.
    pub connection: u64,
    /// Correlation id of the operation, when the client gave one.
    pub request_id: Option<RequestId>,
}

/// A boxed future of a handler.
pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Value, ErrorObject>> + Send>>;

type Erased = Arc<dyn Fn(CallContext, Value) -> HandlerFuture + Send + Sync>;

/// Handlers by wire name.
#[derive(Clone, Default)]
pub struct MethodTable {
    handlers: BTreeMap<&'static str, Erased>,
}

impl std::fmt::Debug for MethodTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.handlers.keys()).finish()
    }
}

impl MethodTable {
    /// An empty table.
    pub fn new() -> MethodTable {
        MethodTable::default()
    }

    /// Registers the handler of method `M`; its params arrive parsed, its result is serialised.
    pub fn register<M, H, F>(&mut self, handler: H)
    where
        M: Method + 'static,
        H: Fn(CallContext, M::Params) -> F + Send + Sync + 'static,
        F: Future<Output = Result<M::Result, ErrorObject>> + Send + 'static,
    {
        let erased: Erased = Arc::new(move |context, params| {
            let parsed = serde_json::from_value::<M::Params>(params);
            match parsed {
                Err(error) => Box::pin(std::future::ready(Err(invalid_params(M::NAME, error)))),
                Ok(params) => {
                    let future = handler(context, params);
                    Box::pin(async move {
                        let result = future.await?;
                        serde_json::to_value(result).map_err(|error| internal(error.to_string()))
                    })
                }
            }
        });
        self.handlers.insert(M::NAME, erased);
    }

    /// Registers an untyped handler (proxies, recorded sessions in tests).
    pub fn register_raw<H>(&mut self, name: &'static str, handler: H)
    where
        H: Fn(CallContext, Value) -> HandlerFuture + Send + Sync + 'static,
    {
        self.handlers.insert(name, Arc::new(handler));
    }

    /// Wire names of the registered methods.
    pub fn names(&self) -> Vec<String> {
        self.handlers.keys().map(|name| name.to_string()).collect()
    }

    /// Calls the handler of `method`; absent `params` count as `{}`.
    pub fn call(&self, method: &str, context: CallContext, params: Option<Value>) -> HandlerFuture {
        match self.handlers.get(method) {
            Some(handler) => handler(
                context,
                params.unwrap_or_else(|| Value::Object(Default::default())),
            ),
            None => Box::pin(std::future::ready(Err(method_not_found(method)))),
        }
    }
}
