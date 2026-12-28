//! Names of profiles and folders over the API: what no name can be, wherever it is given.

mod support;

use serde_json::json;
use support::{create_params, setup};

#[tokio::test]
async fn a_name_that_is_no_name_is_refused_wherever_it_is_given() {
    let setup = setup("names");
    let mut client = setup.client("manager", &[]).await;
    client
        .call(1, "profiles.create", create_params(" Shop "))
        .await;
    let listed = client.call(2, "profiles.list", json!({})).await;
    assert_eq!(listed["result"]["profiles"][0]["name"], "Shop");
    for wrong in ["n".repeat(129), " ".into(), "two\nlines".into()] {
        let renamed = json!({"profile": "Shop", "meta": {"name": wrong}});
        let calls = [
            ("profiles.create", create_params(&wrong)),
            ("profiles.update", renamed),
            ("profiles.clone", json!({"profile": "Shop", "name": wrong})),
        ];
        for (method, params) in calls {
            let answer = client.call(3, method, params).await;
            let kind = &answer["error"]["data"]["kind"];
            assert_eq!(kind, "invalid_params", "{method}: {answer}");
        }
    }
}
