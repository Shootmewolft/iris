use iris_hardware::detect;

#[test]
fn detect_reports_ram_and_cores_of_this_machine() {
    let models_dir = std::env::temp_dir().join("iris-hardware-missing-models-dir");

    let profile = detect(&models_dir);

    assert!(profile.total_ram_bytes > 0);
    assert!(profile.available_ram_bytes > 0);
    assert!(profile.cpu_logical_cores > 0);
}

#[test]
fn system_probe_reports_the_same_machine() {
    use iris_domain::ports::HardwareProbe;
    use iris_hardware::SystemHardware;

    let models_dir = std::env::temp_dir().join("iris-hardware-missing-models-dir");

    let profile = SystemHardware::new(models_dir).profile();

    assert!(profile.total_ram_bytes > 0);
    assert!(profile.cpu_logical_cores > 0);
}
