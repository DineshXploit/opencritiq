// End-to-end integration test template using MockPlatformAdapter.
// Run with: cargo test --workspace
use event_stream::EventBus;
use opencritiq_core::SessionManager;
use shared_types::{ActionKind, ActionRequest, ConnectSessionRequest, Platform};

#[tokio::test]
async fn mock_session_inspect_and_interact() {
    let bus = EventBus::default();
    let manager = SessionManager::new(bus);

    let session = manager
        .connect_mock(&ConnectSessionRequest {
            platform: Platform::Web,
            label: Some("CI Mock".into()),
            target: Some("https://demo.opencritiq.local/login".into()),
            endpoint: None,
            headless: Some(true),
            use_mock: Some(true),
            permissions: None,
        })
        .await;

    let tree = manager.get_ui_tree(&session.id).await.unwrap();
    assert!(!tree.nodes.is_empty());

    let pwd = tree.nodes.iter().find(|n| n.id == "password_001").unwrap();
    assert_eq!(pwd.value.as_deref(), Some("[REDACTED]"));

    let res = manager
        .perform_action(&ActionRequest {
            session_id: session.id.clone(),
            action: ActionKind::Click,
            element_id: Some("signin_btn_001".into()),
            x: None,
            y: None,
            end_x: None,
            end_y: None,
            delta_x: None,
            delta_y: None,
            text: None,
            key: None,
            url_or_package: None,
            duration_ms: None,
            timeout_ms: None,
            confirmed: Some(true),
        })
        .await
        .unwrap();

    assert!(res.success);
    assert!(res.state_changed);

    manager.close_session(&session.id).await.unwrap();
}
