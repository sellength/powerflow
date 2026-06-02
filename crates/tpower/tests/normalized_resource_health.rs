use tpower::{
    de::{AdapterDetails, IORegistry},
    ffi::smc::SMCPowerData,
    model::{SensorAvailability, Unit},
    provider::NormalizedResource,
};

fn ioregistry_with_capacities(raw_max_capacity: i32, design_capacity: i32) -> IORegistry {
    IORegistry {
        adapter_details: AdapterDetails::default(),
        power_telemetry_data: None,
        absolute_capacity: 0,
        amperage: 0,
        voltage: 0,
        apple_raw_battery_voltage: None,
        apple_raw_current_capacity: 3600,
        apple_raw_max_capacity: raw_max_capacity,
        current_capacity: 72,
        cycle_count: 123,
        design_capacity,
        external_connected: false,
        fully_charged: false,
        instant_amperage: 0,
        is_charging: false,
        max_capacity: raw_max_capacity,
        temperature: 3120,
        time_remaining: 300,
        update_time: 1_735_000_000,
    }
}

#[test]
fn normalized_resource_contains_battery_health_snapshot_for_valid_capacity() {
    let io = ioregistry_with_capacities(4800, 5000);
    let normalized = NormalizedResource::from(&io);

    let health = normalized
        .battery_health
        .raw_capacity_health_percent
        .expect("valid capacities should produce battery health");

    assert_eq!(health.unit, Unit::Percent);
    assert!((health.value - 96.0).abs() < f64::EPSILON);
    assert_eq!(
        normalized.battery_health.availability,
        SensorAvailability::Available
    );
}

#[test]
fn invalid_capacity_does_not_become_zero_percent_health() {
    let io = ioregistry_with_capacities(4800, 0);
    let normalized = NormalizedResource::from(&io);

    assert_eq!(normalized.battery_health.raw_capacity_health_percent, None);
    assert_eq!(
        normalized.battery_health.availability,
        SensorAvailability::InvalidValue
    );
}

#[test]
fn old_normalized_capacity_fields_remain_unchanged() {
    let io = ioregistry_with_capacities(4800, 5000);
    let normalized = NormalizedResource::from(&io);

    assert_eq!(normalized.max_capacity, 4800);
    assert_eq!(normalized.design_capacity, 5000);
    assert_eq!(normalized.current_capacity, 3600);
    assert_eq!(normalized.cycle_count, 123);
    assert_eq!(normalized.battery_level, 72);
}

#[test]
fn local_normalized_resource_contains_battery_health_snapshot() {
    let io = ioregistry_with_capacities(4500, 5000);
    let smc = SMCPowerData::default();
    let normalized = NormalizedResource::from((&io, &smc));

    let health = normalized
        .battery_health
        .raw_capacity_health_percent
        .expect("local normalization should also produce battery health");

    assert_eq!(health.unit, Unit::Percent);
    assert!((health.value - 90.0).abs() < f64::EPSILON);
    assert_eq!(
        normalized.battery_health.availability,
        SensorAvailability::Available
    );
    assert!(normalized.is_local);
}
