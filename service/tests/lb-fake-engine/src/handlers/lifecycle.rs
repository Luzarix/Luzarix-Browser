//! `host.*` and `contexts.*`.

use lb_api::{ErrorKind, ErrorObject};
use lb_control::contexts::{ContextCloseParams, ContextOpenParams, ContextTarget};
use lb_control::digest::{
    ConnectionMemory, ConnectionMemoryKind, ContinuityDigest, CookieShape, Sha256Hex, StorageShape,
};
use lb_control::host::{HostStatsResult, ProcessKind, ProcessStats};
use lb_profile_schema::EngineVersion;
use serde_json::{Value, json};

use super::{databases, parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::extensions::Extensions;
use crate::faults::Faults;
use crate::state::{Context, Engine};

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let result = match method {
        "host.stats" => Ok(value(stats(engine))),
        "host.log_level" => params_level(engine, params),
        "host.shutdown" => {
            engine.shutting_down = true;
            Ok(json!({}))
        }
        "contexts.open" => return open(engine, params),
        "contexts.close" => parse::<ContextCloseParams>(params).and_then(|p| {
            engine
                .contexts
                .remove(&p.profile)
                .map(|_| json!({}))
                .ok_or_else(|| not_found("context"))
        }),
        "contexts.flush" => target(engine, params).map(|_| json!({})),
        "contexts.compact" => target(engine, params).map(|context| {
            context.compacted = true;
            value(databases::compact(&context.user_data))
        }),
        "contexts.digest" => {
            let late = Faults::from_environment().late_digest;
            target(engine, params).and_then(|context| match late && !context.compacted {
                true => Err(not_found("digest yet")),
                false => Ok(value(digest(context))),
            })
        }
        _ => return unsupported(method),
    };
    Outcome::plain(result)
}

fn params_level(engine: &mut Engine, params: Value) -> Result<Value, lb_api::ErrorObject> {
    let p: lb_control::host::LogLevelParams = parse(params)?;
    engine
        .log_levels
        .insert(p.category, format!("{:?}", p.level).to_lowercase());
    Ok(json!({}))
}

fn target(engine: &mut Engine, params: Value) -> Result<&mut Context, lb_api::ErrorObject> {
    let p: ContextTarget = parse(params)?;
    engine
        .contexts
        .get_mut(&p.profile)
        .ok_or_else(|| not_found("context"))
}

fn open(engine: &mut Engine, params: Value) -> Outcome {
    let p: ContextOpenParams = match parse(params) {
        Ok(p) => p,
        Err(problem) => return Outcome::plain(Err(problem)),
    };
    // The engine's rule (ADR 0008): a context names the gateway the host was started with.
    if let Ok(host_gateway) = std::env::var("LUZARIX_GATEWAY")
        && host_gateway != p.network.gateway.to_string()
    {
        return Outcome::plain(Err(ErrorObject::new(
            ErrorKind::NotSupported,
            "the context's gateway is not this host's gateway",
        )));
    }
    // The same for the graphics driver's settings (ADR 0012).
    let host_level = std::env::var(lb_control::ENV_ANISOTROPIC_FILTERING).ok();
    if host_level != p.model.host_anisotropy().map(|level| level.to_string()) {
        return Outcome::plain(Err(ErrorObject::new(
            ErrorKind::NotSupported,
            "the host was started with another anisotropic filtering",
        )));
    }
    let mut context = Context {
        user_data: p.paths.user_data.clone().into(),
        ..Context::default()
    };
    databases::grow(&context.user_data);
    let page = super::pages::add_page(&mut context, "about:blank", false);
    let mut events = extension_events(&mut context, &p);
    engine.contexts.insert(p.profile, context);
    let event = json!({ "profile": p.profile, "page": page });
    events.push(("page.created".into(), event));
    Outcome {
        result: Ok(json!({})),
        events,
    }
}

/// Prepares the extensions as the settings say: a package that cannot be installed is a warning, and what is on is
/// told when it differs from the settings.
fn extension_events(context: &mut Context, p: &ContextOpenParams) -> Vec<(String, Value)> {
    let on = &p.settings.extensions;
    let changes = p.settings.extension_changes.clone().unwrap_or_default();
    context.extensions = Extensions::of(&p.paths.user_data);
    let failed = context.extensions.prepare(on, &changes);
    let mut events: Vec<(String, Value)> = failed
        .into_iter()
        .map(|message| {
            let warning =
                json!({"category": "extensions", "message": message, "profile": p.profile});
            ("host.warning".to_string(), warning)
        })
        .collect();
    let mut wanted = on.clone();
    wanted.sort();
    let enabled = context.extensions.enabled();
    if enabled != wanted {
        let changed = json!({"profile": p.profile, "enabled": enabled});
        events.push(("extensions.changed".into(), changed));
    }
    events
}

fn stats(engine: &Engine) -> HostStatsResult {
    let pid = std::process::id();
    let mut processes = vec![ProcessStats {
        pid,
        kind: ProcessKind::Browser,
        memory_bytes: 80 << 20,
        cpu_percent: 0.5,
        profile: None,
    }];
    for (offset, id) in engine.contexts.keys().enumerate() {
        processes.push(ProcessStats {
            pid: pid + 1 + offset as u32,
            kind: ProcessKind::Renderer,
            memory_bytes: 40 << 20,
            cpu_percent: 0.0,
            profile: Some(*id),
        });
    }
    HostStatsResult { processes }
}

fn hash(text: &str) -> Sha256Hex {
    // Not SHA-256: a stable stand-in of the right shape for the fake engine.
    let mut state = 0xcbf2_9ce4_8422_2325u64;
    let mut out = String::with_capacity(64);
    for round in 0..4u64 {
        for byte in text.bytes().chain(round.to_le_bytes()) {
            state = (state ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        out.push_str(&format!("{state:016x}"));
    }
    Sha256Hex(out)
}

fn digest(context: &Context) -> ContinuityDigest {
    let cookies = context
        .cookies
        .iter()
        .map(|c| CookieShape {
            domain: c.domain.clone(),
            name: c.name.clone(),
            path: c.path.clone(),
            partition_key: c.partition_key.clone(),
            session: c.expires.is_none(),
            expires_minute: c.expires.map(|e| (e as i64) / 60 * 60),
            created: c.created.unwrap_or_default() as i64,
            http_only: c.http_only,
            secure: c.secure,
            same_site: c.same_site,
            priority: c.priority,
        })
        .collect();
    let storage = context
        .storage
        .iter()
        .map(|(origin, kinds)| {
            (
                origin.clone(),
                StorageShape {
                    kinds: kinds.clone(),
                    keys: hash(origin),
                },
            )
        })
        .collect();
    let surfaces = ["navigator", "screen", "webgl", "audio"]
        .iter()
        .map(|g| (g.to_string(), hash(g)))
        .collect();
    ContinuityDigest {
        engine: EngineVersion(crate::FAKE_VERSION.into()),
        surfaces,
        cookies,
        storage,
        site_settings: hash("site settings"),
        connections: vec![ConnectionMemory {
            kind: ConnectionMemoryKind::StrictTransport,
            id: hash("remembered site"),
            expires_minute: 4_102_444_800,
        }],
        catalog: Vec::new(),
    }
}
