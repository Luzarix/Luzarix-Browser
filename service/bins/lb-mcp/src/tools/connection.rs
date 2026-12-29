//! `create_profile`, where the way to the internet is chosen, and `change_exit`.

use serde_json::{Value, json};

use super::{args, definition, schema};
use crate::output::ToolOutput;
use crate::session::Session;

pub(crate) fn definitions() -> Vec<Value> {
    vec![
        definition(
            "create_profile",
            "Creates a browser profile with a device of its own. It goes to the internet directly unless `proxy` or \
             `tor` is given. Sites see that an address belongs to Tor, and some ask for a captcha or refuse.",
            schema(
                json!({"name": {"type": "string", "description": "name of the profile"},
                       "proxy": {"type": "string", "description": "proxy URL, `socks5://user:pass@host:port`"},
                       "tor": {"type": "boolean", "description": "go through the Tor network"},
                       "tor_country": {"type": "string",
                                       "description": "leave the Tor network in this country, two letters (`DE`)"}}),
                &["name"],
            ),
        ),
        definition(
            "change_exit",
            "Gives a running profile that goes through the Tor network another address in the same country. \
             Connections that are open end; cookies and pages stay.",
            schema(
                json!({"profile": {"type": "string", "description": "profile name or id"}}),
                &["profile"],
            ),
        ),
    ]
}

pub(crate) async fn run(session: &Session, name: &str, arguments: &Value) -> Option<ToolOutput> {
    Some(match name {
        "create_profile" => create(session, arguments).await,
        "change_exit" => change_exit(session, arguments).await,
        _ => return None,
    })
}

/// The params of `profiles.create`.
fn creation(name: &str, arguments: &Value) -> Value {
    let mut params = json!({"meta": {"name": name}, "device": {"generate": {}}});
    if let Some(proxy) = args::optional(arguments, "proxy") {
        params["proxy_url"] = json!(proxy);
    }
    let country = args::optional(arguments, "tor_country");
    if country.is_some() || args::flag(arguments, "tor") {
        params["network"] = json!({"tor": {}});
        if let Some(country) = country {
            params["network"]["tor"]["country"] = json!(country);
        }
    }
    params
}

async fn create(session: &Session, arguments: &Value) -> ToolOutput {
    let name = match args::required(arguments, "name") {
        Ok(name) => name,
        Err(failure) => return failure,
    };
    match session
        .call("profiles.create", creation(&name, arguments))
        .await
    {
        Ok(made) => {
            let id = made["profile"]["id"].as_str().unwrap_or("?");
            ToolOutput::text(format!("{name} is created: {id}"))
        }
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

async fn change_exit(session: &Session, arguments: &Value) -> ToolOutput {
    let profile = match args::required(arguments, "profile") {
        Ok(profile) => profile,
        Err(failure) => return failure,
    };
    match session
        .call("profiles.change_exit", json!({"profile": profile}))
        .await
    {
        Ok(changed) => {
            let country = changed["exit"]["country"].as_str().unwrap_or("?");
            let address = changed["exit"]["ip"].as_str().unwrap_or("?");
            ToolOutput::text(format!("{profile} now leaves from {address} ({country})"))
        }
        Err(failure) => ToolOutput::failure(failure.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_internet_is_one_of_three() {
        let direct = creation("A", &json!({}));
        assert!(direct.get("network").is_none() && direct.get("proxy_url").is_none());
        let proxy = creation("A", &json!({"proxy": "socks5://127.0.0.1:9"}));
        assert_eq!(proxy["proxy_url"], "socks5://127.0.0.1:9");
        let anywhere = creation("A", &json!({"tor": true}));
        assert_eq!(anywhere["network"], json!({"tor": {}}));
        let berlin = creation("A", &json!({"tor_country": "DE"}));
        assert_eq!(berlin["network"], json!({"tor": {"country": "DE"}}));
    }
}
