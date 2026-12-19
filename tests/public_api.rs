use neuralcore::{CoreConfig, HealthStatus, NeuralCore, VERSION, contracts::HealthCheck};

#[test]
fn public_library_api_creates_a_ready_context() {
    let config = CoreConfig::new("integration-core").expect("valid configuration");
    let core = NeuralCore::new(config);
    let report = core.health();

    assert_eq!(report.status, HealthStatus::Ready);
    assert_eq!(report.instance_name, "integration-core");
    assert_eq!(report.version, VERSION);
}

#[test]
fn public_library_api_rejects_invalid_configuration() {
    assert!(CoreConfig::new(" ").is_err());
}
