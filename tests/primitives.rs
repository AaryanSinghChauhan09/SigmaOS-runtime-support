//! AAA integration tests for sigmaos-runtime-support primitives.

use sigmaos_runtime_support::config::Config;
use sigmaos_runtime_support::crypto::entropy::get_entropy_bytes;
use sigmaos_runtime_support::error::ComponentError;
use sigmaos_runtime_support::klib::rng::SigmaRng;
use sigmaos_runtime_support::orchestrator::{SystemOrchestrator, SystemState};
use sigmaos_runtime_support::service::{Service, ServiceStatus};

#[test]
fn config_validate_rejects_empty_log_level_aaa() {
    // Arrange
    let cfg = Config {
        enabled: true,
        log_level: String::new(),
        max_processes: 4,
    };
    // Act + Assert
    assert!(matches!(cfg.validate(), Err(ComponentError::Config(_))));
}

#[test]
fn config_validate_rejects_zero_max_processes_aaa() {
    // Arrange
    let cfg = Config {
        enabled: true,
        log_level: "info".into(),
        max_processes: 0,
    };
    // Act + Assert
    assert!(matches!(cfg.validate(), Err(ComponentError::Config(_))));
}

#[test]
fn config_file_roundtrip_aaa() {
    // Arrange
    let dir = std::env::temp_dir().join(format!("sigmaos-rs-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.toml");
    let cfg = Config {
        enabled: false,
        log_level: "debug".into(),
        max_processes: 8,
    };
    // Act
    cfg.to_file(path.to_str().unwrap()).unwrap();
    let loaded = Config::from_file(path.to_str().unwrap()).unwrap();
    // Assert
    assert_eq!(loaded.log_level, "debug");
    assert_eq!(loaded.max_processes, 8);
    assert!(!loaded.enabled);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn config_from_file_rejects_invalid_toml_aaa() {
    // Arrange
    let dir = std::env::temp_dir().join(format!("sigmaos-rs-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bad.toml");
    std::fs::write(&path, "not = [valid").unwrap();
    // Act + Assert
    assert!(Config::from_file(path.to_str().unwrap()).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn entropy_fills_buffer_nonzero_aaa() {
    // Arrange
    let mut buf = [0u8; 32];
    // Act
    get_entropy_bytes(&mut buf);
    // Assert — OS entropy must not return all zeros
    assert!(buf.iter().any(|&b| b != 0));
}

#[test]
fn klib_rng_is_deterministic_aaa() {
    // Arrange
    let mut a = SigmaRng::new(42);
    let mut b = SigmaRng::new(42);
    let mut ba = [0u8; 16];
    let mut bb = [0u8; 16];
    // Act
    a.fill_bytes(&mut ba);
    b.fill_bytes(&mut bb);
    // Assert — same seed, same stream
    assert_eq!(ba, bb);
}

#[test]
fn klib_rng_differs_across_seeds_aaa() {
    // Arrange
    let mut a = SigmaRng::new(1);
    let mut b = SigmaRng::new(2);
    let mut ba = [0u8; 16];
    let mut bb = [0u8; 16];
    // Act
    a.fill_bytes(&mut ba);
    b.fill_bytes(&mut bb);
    // Assert
    assert_ne!(ba, bb);
}

#[test]
fn orchestrator_transitions_state_aaa() {
    // Arrange
    let mut orch = SystemOrchestrator::new();
    // Act
    orch.transition(SystemState::Running);
    // Assert
    assert_eq!(orch.state(), &SystemState::Running);
    assert!(orch.pid() > 0);
}

#[test]
fn service_start_stop_lifecycle_aaa() {
    // Arrange
    let mut svc = Service::new(Config::default());
    // Act + Assert — start from stopped
    assert_eq!(svc.status(), &ServiceStatus::Stopped);
    svc.start().unwrap();
    assert!(svc.is_running());
    // double-start fails fast
    assert!(svc.start().is_err());
    // stop works once
    svc.stop().unwrap();
    assert!(!svc.is_running());
    // double-stop fails fast
    assert!(svc.stop().is_err());
}
