//! `extensions.*` of a context.

use lb_api::{ErrorKind, ErrorObject};
use lb_control::contexts::ContextTarget;
use lb_control::extensions::{
    ExtensionSwitchParams, ExtensionTarget, InstalledExtensions, PackageInstallParams,
};
use lb_profile_schema::ProfileId;
use lb_profile_schema::start::ExtensionId;
use serde_json::{Value, json};

use super::{parse, value};
use crate::dispatch::{Outcome, not_found, unsupported};
use crate::extensions::Extensions;
use crate::state::Engine;

type Answer = Result<Value, ErrorObject>;

pub(crate) fn call(engine: &mut Engine, method: &str, params: Value) -> Outcome {
    let before = params["profile"].as_str().map(str::to_string);
    let result = match method {
        "extensions.list" => return Outcome::plain(list(engine, params)),
        "extensions.install" => install(engine, params),
        "extensions.update" => update(engine, params),
        "extensions.remove" => remove(engine, params),
        _ => return unsupported(method),
    };
    let changed = before.filter(|_| result.is_ok()).and_then(|profile| {
        let enabled = engine.context(&profile)?.extensions.enabled();
        Some(json!({"profile": profile, "enabled": enabled}))
    });
    Outcome {
        result,
        events: changed
            .map(|params| ("extensions.changed".to_string(), params))
            .into_iter()
            .collect(),
    }
}

fn of(engine: &mut Engine, profile: ProfileId) -> Result<&mut Extensions, ErrorObject> {
    let context = engine.contexts.get_mut(&profile);
    context
        .map(|c| &mut c.extensions)
        .ok_or_else(|| not_found("context"))
}

fn one(extensions: &Extensions, id: &ExtensionId) -> Answer {
    extensions
        .get(id)
        .map(value)
        .ok_or_else(|| not_found("extension"))
}

fn list(engine: &mut Engine, params: Value) -> Answer {
    let p: ContextTarget = parse(params)?;
    let extensions = of(engine, p.profile)?.list();
    Ok(value(InstalledExtensions { extensions }))
}

fn install(engine: &mut Engine, params: Value) -> Answer {
    let p: PackageInstallParams = parse(params)?;
    let extensions = of(engine, p.profile)?;
    extensions
        .install(&p.package, p.enable)
        .map_err(|problem| ErrorObject::new(ErrorKind::InvalidParams, problem))?;
    if let Some(pin) = p.pin {
        extensions.pin(&p.package.id, pin);
    }
    extensions.save();
    one(extensions, &p.package.id)
}

fn update(engine: &mut Engine, params: Value) -> Answer {
    let p: ExtensionSwitchParams = parse(params)?;
    let extensions = of(engine, p.profile)?;
    one(extensions, &p.extension)?;
    if let Some(on) = p.enabled {
        extensions.switch(&p.extension, on);
    }
    if let Some(pinned) = p.pinned {
        extensions.pin(&p.extension, pinned);
    }
    extensions.save();
    one(extensions, &p.extension)
}

fn remove(engine: &mut Engine, params: Value) -> Answer {
    let p: ExtensionTarget = parse(params)?;
    let extensions = of(engine, p.profile)?;
    if !extensions.remove(&p.extension) {
        return Err(not_found("extension"));
    }
    extensions.save();
    Ok(json!({}))
}
