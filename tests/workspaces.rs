//! Workspaces (contract 0.7.0) with mocked HTTP: the 5 operations and the
//! `Corvo-Workspace` header. All data is fictitious.

use corvo_nfse::*;
use serde_json::{json, Value};
use wiremock::matchers::{header as has_header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const KEY: &str = "corvo_test_0123456789abcdef0123456789abcdef01234567";
const WS_A: &str = "11111111-1111-4111-8111-111111111111";
const WS_B: &str = "22222222-2222-4222-8222-222222222222";

fn client(server: &MockServer) -> Corvo {
    Corvo::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .build()
        .unwrap()
}

fn client_in(server: &MockServer, workspace: &str) -> Corvo {
    Corvo::builder()
        .api_key(KEY)
        .base_url(server.uri())
        .workspace_id(workspace)
        .build()
        .unwrap()
}

/// A server answering every request with `status` and `body`.
async fn answering(status: u16, body: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    server
}

async fn requests(server: &MockServer) -> Vec<Request> {
    server.received_requests().await.unwrap()
}

fn header(request: &Request, name: &str) -> Option<String> {
    request
        .headers
        .get(name)
        .map(|v| v.to_str().unwrap().to_owned())
}

fn workspaces_sent(requests: &[Request]) -> Vec<Option<String>> {
    requests
        .iter()
        .map(|r| header(r, "corvo-workspace"))
        .collect()
}

fn body(request: &Request) -> Value {
    serde_json::from_slice(&request.body).unwrap_or(Value::Null)
}

fn workspace() -> Value {
    json!({
        "id": WS_A, "name": "Cliente Exemplo", "externalId": "cliente-1",
        "monthlyLimit": 100, "used": 3, "remaining": 97, "createdAt": "2026-12-25T00:00:00Z"
    })
}

fn page(items: Value, next: Option<&str>) -> Value {
    json!({
        "data": items,
        "pagination": { "limit": 50, "hasMore": next.is_some(), "nextCursor": next }
    })
}

#[tokio::test]
async fn create_sends_body_and_idempotency_key_and_returns_the_workspace() {
    for status in [200, 201] {
        let server = answering(status, json!({ "data": workspace() })).await;
        let mut params = WorkspaceCreateParams::new("Cliente Exemplo");
        params.external_id = Some("cliente-1".into());
        params.monthly_limit = Some(100);
        let created = client_in(&server, WS_B)
            .workspaces()
            .create(&params, Some("cliente-1-v1"))
            .await
            .unwrap();
        assert_eq!((created.id.as_str(), created.used), (WS_A, 3));
        assert_eq!(created.monthly_limit, Some(100));

        let sent = &requests(&server).await[0];
        assert_eq!(sent.method.as_str(), "POST");
        assert_eq!(sent.url.path(), "/v1/workspaces");
        assert_eq!(
            body(sent),
            json!({ "name": "Cliente Exemplo", "externalId": "cliente-1", "monthlyLimit": 100 })
        );
        assert_eq!(
            header(sent, "idempotency-key").as_deref(),
            Some("cliente-1-v1")
        );
        assert_eq!(header(sent, "x-api-key").as_deref(), Some(KEY));
        assert_eq!(header(sent, "corvo-workspace"), None);
    }
}

#[tokio::test]
async fn create_with_only_a_name_sends_nothing_else() {
    let server = answering(201, json!({ "data": workspace() })).await;
    client(&server)
        .workspaces()
        .create(&WorkspaceCreateParams::new("Cliente Exemplo"), None)
        .await
        .unwrap();
    let sent = &requests(&server).await[0];
    assert_eq!(body(sent), json!({ "name": "Cliente Exemplo" }));
    assert_eq!(header(sent, "idempotency-key"), None);
}

#[tokio::test]
async fn list_and_iterate_send_the_filters_and_follow_the_cursor() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/workspaces"))
        .and(query_param("cursor", "next"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(json!([workspace()]), None)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/workspaces"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(page(json!([workspace()]), Some("next"))),
        )
        .mount(&server)
        .await;
    let corvo = client_in(&server, WS_B);
    let params = WorkspaceListParams {
        external_id: Some("cliente-1".into()),
        limit: Some(1),
        cursor: None,
    };
    let first = corvo.workspaces().list(&params).await.unwrap();
    assert_eq!(first.pagination.next_cursor.as_deref(), Some("next"));
    let all = corvo.workspaces().iterate(&params).collect().await.unwrap();
    assert_eq!(all.len(), 2);
    let with_cursor = WorkspaceListParams {
        cursor: Some("next".into()),
        ..Default::default()
    };
    corvo.workspaces().list(&with_cursor).await.unwrap();

    let sent = requests(&server).await;
    let queries: Vec<&str> = sent.iter().map(|r| r.url.query().unwrap()).collect();
    assert_eq!(
        queries,
        [
            "externalId=cliente-1&limit=1",
            "externalId=cliente-1&limit=1",
            "externalId=cliente-1&limit=1&cursor=next",
            "cursor=next",
        ]
    );
    assert_eq!(workspaces_sent(&sent), [None, None, None, None]);
}

#[tokio::test]
async fn get_and_usage_hit_their_routes_without_the_header() {
    let server = answering(200, json!({ "data": workspace() })).await;
    client_in(&server, WS_B)
        .workspaces()
        .get(WS_A)
        .await
        .unwrap();
    let sent = requests(&server).await;
    assert_eq!(sent[0].method.as_str(), "GET");
    assert_eq!(sent[0].url.path(), format!("/v1/workspaces/{WS_A}"));
    assert_eq!(workspaces_sent(&sent), [None]);

    let server = answering(
        200,
        json!({ "data": {
            "periodStart": "2026-12-01T00:00:00Z", "periodEnd": "2027-01-01T00:00:00Z",
            "included": 500, "used": 3, "remaining": 497,
            "workspaces": [{
                "id": WS_A, "name": "Cliente Exemplo", "externalId": null, "monthlyLimit": null,
                "used": 3, "remaining": null, "isPrincipal": false
            }]
        }}),
    )
    .await;
    let usage = client(&server)
        .with_workspace(WS_B)
        .workspaces()
        .usage()
        .await
        .unwrap();
    assert_eq!((usage.used, usage.included), (3, Some(500)));
    assert!(!usage.workspaces[0].is_principal);
    let sent = requests(&server).await;
    assert_eq!(sent[0].url.path(), "/v1/workspaces/usage");
    assert_eq!(workspaces_sent(&sent), [None]);
}

#[tokio::test]
async fn update_tells_absent_from_null_in_the_json() {
    let cases = [
        (WorkspaceUpdateParams::default(), json!({})),
        (
            WorkspaceUpdateParams {
                monthly_limit: Some(None),
                ..Default::default()
            },
            json!({ "monthlyLimit": null }),
        ),
        (
            WorkspaceUpdateParams {
                monthly_limit: Some(Some(50)),
                ..Default::default()
            },
            json!({ "monthlyLimit": 50 }),
        ),
        (
            WorkspaceUpdateParams {
                name: Some("Outro Nome".into()),
                external_id: Some("cliente-2".into()),
                monthly_limit: None,
            },
            json!({ "name": "Outro Nome", "externalId": "cliente-2" }),
        ),
    ];
    for (params, expected) in cases {
        let server = answering(200, json!({ "data": workspace() })).await;
        client_in(&server, WS_B)
            .workspaces()
            .update(WS_A, &params)
            .await
            .unwrap();
        let sent = &requests(&server).await[0];
        assert_eq!(sent.method.as_str(), "PATCH");
        assert_eq!(sent.url.path(), format!("/v1/workspaces/{WS_A}"));
        assert_eq!(body(sent), expected);
        assert_eq!(header(sent, "corvo-workspace"), None);
        // The same distinction survives a round trip of the params.
        assert_eq!(
            serde_json::from_value::<WorkspaceUpdateParams>(expected).unwrap(),
            params
        );
    }
}

#[tokio::test]
async fn header_from_builder_derived_override_and_absent() {
    let server = answering(200, json!({})).await;
    let plain = client(&server);
    let bound = client_in(&server, WS_A);
    let derived = plain.with_workspace(WS_B);
    let overridden = bound.with_workspace(WS_B);
    let cleared = bound.without_workspace();
    for corvo in [
        &plain,
        &bound,
        &derived,
        &overridden,
        &cleared,
        &plain,
        &bound,
    ] {
        corvo.companies().remove("c1").await.unwrap();
    }
    let a = Some(WS_A.to_owned());
    let b = Some(WS_B.to_owned());
    assert_eq!(
        workspaces_sent(&requests(&server).await),
        [None, a.clone(), b.clone(), b, None, None, a]
    );
}

#[tokio::test]
async fn without_a_workspace_the_request_has_the_same_headers_as_before() {
    let server = answering(200, json!({})).await;
    client(&server).companies().remove("c1").await.unwrap();
    let sent = &requests(&server).await[0];
    let mut names: Vec<&str> = sent.headers.keys().map(|k| k.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["accept", "host", "user-agent", "x-api-key"]);
}

#[tokio::test]
async fn public_routes_never_send_the_header() {
    let server = answering(200, json!({ "data": null })).await;
    let corvo = client_in(&server, WS_A);
    let _ = corvo.plans().list(None, None, None).await;
    let _ = corvo.plans().get("solo", None).await;
    let _ = corvo.plans().quote(10).await;
    let _ = corvo.health().live().await;
    let _ = corvo.health().ready().await;
    let sent = requests(&server).await;
    assert_eq!(sent.len(), 5);
    assert_eq!(workspaces_sent(&sent), vec![None; 5]);
}

#[tokio::test]
async fn downloads_multipart_and_idempotent_posts_carry_the_header() {
    let server = answering(200, json!({ "data": null })).await;
    let corvo = client(&server).with_workspace(WS_A);
    let _ = corvo.invoices().pdf("inv_1").await;
    let _ = corvo.invoices().xml("inv_1").await;
    let _ = corvo
        .invoices()
        .send_email("inv_1", None, Some("email-1"))
        .await;
    let _ = corvo
        .certificates()
        .upload_office(&CertificateUploadParams::new(vec![1], "senha-ficticia"))
        .await;
    let sent = requests(&server).await;
    assert_eq!(sent.len(), 4);
    assert_eq!(workspaces_sent(&sent), vec![Some(WS_A.to_owned()); 4]);
}

#[tokio::test]
async fn every_page_and_a_retry_keep_the_same_workspace() {
    let server = MockServer::start().await;
    // The second page fails once with 429; the caller iterates again.
    Mock::given(method("GET"))
        .and(path("/v1/companies"))
        .and(query_param("cursor", "next"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "statusCode": 429, "code": "ERROR_RATE_LIMIT_EXCEEDED", "message": "nope"
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/companies"))
        .and(query_param("cursor", "next"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(json!([]), None)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/companies"))
        .and(has_header("corvo-workspace", WS_A))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(json!([]), Some("next"))))
        .mount(&server)
        .await;
    let corvo = client(&server).with_workspace(WS_A);
    let first = corvo
        .companies()
        .iterate(Default::default())
        .collect()
        .await;
    assert_eq!(first.unwrap_err().status(), 429);
    corvo
        .companies()
        .iterate(Default::default())
        .collect()
        .await
        .unwrap();
    assert_eq!(
        workspaces_sent(&requests(&server).await),
        vec![Some(WS_A.to_owned()); 4]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_tasks_do_not_mix_workspaces() {
    let server = answering(200, json!({})).await;
    let corvo = client(&server);
    let tasks: Vec<_> = (0..40)
        .map(|i| {
            let workspace = if i % 2 == 0 { WS_A } else { WS_B };
            let derived = corvo.with_workspace(workspace);
            tokio::spawn(async move {
                for _ in 0..3 {
                    derived.companies().remove(workspace).await.unwrap();
                }
            })
        })
        .collect();
    for task in tasks {
        task.await.unwrap();
    }
    let sent = requests(&server).await;
    assert_eq!(sent.len(), 120);
    for request in &sent {
        let workspace = header(request, "corvo-workspace").unwrap();
        assert_eq!(request.url.path(), format!("/v1/companies/{workspace}"));
    }
}

#[tokio::test]
async fn a_blank_or_malformed_id_never_falls_back_to_the_workspace_of_the_key() {
    let server = answering(200, json!({})).await;
    let corvo = client(&server);
    for bad in ["", "   ", "a\nb"] {
        let error = corvo
            .with_workspace(bad)
            .companies()
            .remove("c1")
            .await
            .unwrap_err();
        assert_eq!(error.code(), "configuration");
        let built = Corvo::builder()
            .api_key(KEY)
            .base_url(server.uri())
            .workspace_id(bad)
            .build();
        assert_eq!(built.unwrap_err().code(), "configuration");
    }
    assert!(requests(&server).await.is_empty());
}

#[tokio::test]
async fn workspace_errors_reach_the_caller() {
    for (status, code) in [
        (404, "ERROR_WORKSPACE_NOT_FOUND"),
        (403, "ERROR_WORKSPACE_KEY_NOT_ALLOWED"),
        (400, "ERROR_WORKSPACE_HEADER_NOT_ALLOWED"),
        (403, "ERROR_WORKSPACE_PLAN_REQUIRED"),
        (403, "ERROR_WORKSPACE_PLAN_SHARED"),
        (409, "ERROR_WORKSPACE_EXTERNAL_ID_TAKEN"),
        (409, "ERROR_WORKSPACE_PENDING_DELETION"),
        (400, "ERROR_WORKSPACE_SHARING_UNAVAILABLE"),
        (409, "ERROR_WORKSPACE_LIMIT_REACHED"),
        (409, "ERROR_ACCOUNT_DELETION_PENDING"),
    ] {
        let server = answering(
            status,
            json!({ "statusCode": status, "code": code, "message": "nope", "requestId": WS_B }),
        )
        .await;
        let error = client(&server).workspaces().get(WS_A).await.unwrap_err();
        assert_eq!((error.status(), error.code()), (status, code));
        assert_eq!(error.request_id(), Some(WS_B));
    }
}

#[test]
fn webhook_events_and_deliveries_read_the_optional_workspace_id() {
    let mut event = json!({
        "id": "evt_1", "type": "nfse.invoice.authorized", "environment": "test",
        "createdAt": "2026-12-25T00:00:00Z", "data": { "id": "inv_1" }, "workspaceId": WS_A
    });
    let parsed: WebhookEvent = serde_json::from_value(event.clone()).unwrap();
    assert_eq!(parsed.workspace_id.as_deref(), Some(WS_A));
    event.as_object_mut().unwrap().remove("workspaceId");
    let parsed: WebhookEvent = serde_json::from_value(event).unwrap();
    assert_eq!(parsed.workspace_id, None);

    let delivery: WebhookDelivery = serde_json::from_value(json!({
        "id": "d1", "tenantId": WS_B, "webhookConfigId": "w1", "eventType": "nfse.invoice.authorized",
        "environment": "test", "url": "https://example.com/hook", "status": "sent",
        "retryCount": 0, "createdAt": "2026-12-25T00:00:00Z", "workspaceId": WS_A
    }))
    .unwrap();
    assert_eq!(delivery.workspace_id.as_deref(), Some(WS_A));
}
