//! The method table: wire name → handler with typed params and result.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use lb_api::{ErrorObject, local_only};
use lb_rpc::{Method, RequestId};
use serde_json::Value;

use crate::access::Access;
use crate::errors::{internal, invalid_params, method_not_found};

/// What a handler knows about the call.
#[derive(Debug, Clone)]
pub struct CallContext {
    /// Client name from `session.hello` (`lbctl/0.1.0`).
    pub client: String,
    /// Connection number, unique while the server runs.
    pub connection: u64,
    /// Where the client is.
    pub access: Access,
    /// Correlation id of the operation, when the client gave one.
    pub request_id: Option<RequestId>,
}

/// A boxed future of a handler.
pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<Value, ErrorObject>> + Send>>;

type Erased = Arc<dyn Fn(CallContext, Value) -> HandlerFuture + Send + Sync>;

/// The params of a call of `M`, when the client may make it. The rules look at the params as the handler will read
/// them, not as they were written: serde also takes a struct as an array of its members.
fn admitted<M: Method>(access: Access, params: Value) -> Result<M::Params, ErrorObject> {
    let params: M::Params =
        serde_json::from_value(params).map_err(|error| invalid_params(M::NAME, error))?;
    if let Access::Network { same_computer } = access {
        let read = serde_json::to_value(&params).map_err(|error| internal(error.to_string()))?;
        if let Some(refusal) = local_only::refusal(M::NAME, &read, same_computer) {
            return Err(refusal);
        }
    }
    Ok(params)
}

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

    /// Registers the handler of method `M`; its params arrive parsed, its result is serialised. A call that is for
    /// programs on this computer only ([`local_only`]) never reaches the handler from the network.
    pub fn register<M, H, F>(&mut self, handler: H)
    where
        M: Method + 'static,
        H: Fn(CallContext, M::Params) -> F + Send + Sync + 'static,
        F: Future<Output = Result<M::Result, ErrorObject>> + Send + 'static,
    {
        let erased: Erased =
            Arc::new(
                move |context, params| match admitted::<M>(context.access, params) {
                    Err(problem) => Box::pin(std::future::ready(Err(problem))),
                    Ok(params) => {
                        let future = handler(context, params);
                        Box::pin(async move {
                            let result = future.await?;
                            serde_json::to_value(result)
                                .map_err(|error| internal(error.to_string()))
                        })
                    }
                },
            );
        self.handlers.insert(M::NAME, erased);
    }

    /// Registers an untyped handler (recorded sessions in tests); it decides itself what the network may ask.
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
