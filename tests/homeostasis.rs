use neuralcore::{
    HomeostasisConfig, HomeostasisError, LearningEventLogConfig,
};

fn valid() -> HomeostasisConfig {
    HomeostasisConfig::default()
}

#[test]
fn hc_001_rejects_invalid_homeostasis_and_log_configuration() {
    assert!(valid().validate().is_ok());
    assert!(LearningEventLogConfig::default().validate().is_ok());
    assert!(LearningEventLogConfig::new(1).is_ok());
    assert!(LearningEventLogConfig::new(1_000_000).is_ok());

    let invalid_homeostasis = [
        HomeostasisConfig { target_rate_per_step: f64::NAN, ..valid() },
        HomeostasisConfig { target_rate_per_step: f64::INFINITY, ..valid() },
        HomeostasisConfig { target_rate_per_step: -f64::EPSILON, ..valid() },
        HomeostasisConfig { target_rate_per_step: 1.0 + f64::EPSILON, ..valid() },
        HomeostasisConfig { gain: f64::NAN, ..valid() },
        HomeostasisConfig { gain: f64::INFINITY, ..valid() },
        HomeostasisConfig { gain: 0.0, ..valid() },
        HomeostasisConfig { gain: 1.0 + f64::EPSILON, ..valid() },
        HomeostasisConfig { factor_min: f64::NAN, ..valid() },
        HomeostasisConfig { factor_min: f64::INFINITY, ..valid() },
        HomeostasisConfig { factor_min: 0.0, ..valid() },
        HomeostasisConfig { factor_min: 1.0 + f64::EPSILON, ..valid() },
        HomeostasisConfig { factor_max: f64::NAN, ..valid() },
        HomeostasisConfig { factor_max: f64::INFINITY, ..valid() },
        HomeostasisConfig { factor_max: 1.0 - f64::EPSILON, ..valid() },
        HomeostasisConfig { factor_min: 1.1, factor_max: 1.0, ..valid() },
        HomeostasisConfig { weight_min_na: f64::NAN, ..valid() },
        HomeostasisConfig { weight_min_na: f64::INFINITY, ..valid() },
        HomeostasisConfig { weight_min_na: -f64::EPSILON, ..valid() },
        HomeostasisConfig { weight_max_na: f64::NAN, ..valid() },
        HomeostasisConfig { weight_max_na: f64::INFINITY, ..valid() },
        HomeostasisConfig { weight_max_na: 0.0, ..valid() },
        HomeostasisConfig { weight_min_na: 2.0, weight_max_na: 1.0, ..valid() },
    ];

    for config in invalid_homeostasis {
        assert_eq!(config.validate(), Err(HomeostasisError::InvalidConfig));
    }

    for capacity in [0, 1_000_001, usize::MAX] {
        assert_eq!(
            LearningEventLogConfig::new(capacity),
            Err(HomeostasisError::InvalidEventLogCapacity)
        );
    }
}
