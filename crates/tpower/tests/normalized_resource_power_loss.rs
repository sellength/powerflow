use tpower::{
    de::{AdapterDetails, IORegistry, PowerTelemetryData},
    ffi::smc::SMCPowerData,
    provider::NormalizedResource,
};

fn ioregistry_with_adapter_efficiency_loss(loss_mw: Option<i32>) -> IORegistry {
    IORegistry {
        adapter_details: AdapterDetails::default(),
        power_telemetry_data: loss_mw.map(|adapter_efficiency_loss| PowerTelemetryData {
            adapter_efficiency_loss,
            ..Default::default()
        }),
        absolute_capacity: 0,
        amperage: 0,
        voltage: 0,
        apple_raw_battery_voltage: None,
        apple_raw_current_capacity: 3600,
        apple_raw_max_capacity: 4800,
        current_capacity: 72,
        cycle_count: 123,
        design_capacity: 5000,
        external_connected: false,
        fully_charged: false,
        instant_amperage: 0,
        is_charging: false,
        max_capacity: 4800,
        temperature: 3120,
        time_remaining: 300,
        update_time: 1_735_000_000,
    }
}

#[test]
fn local_normalized_resource_exposes_external_connected_state() {
    let mut io = ioregistry_with_adapter_efficiency_loss(Some(0));
    io.external_connected = true;
    let smc = SMCPowerData::default();
    let normalized = NormalizedResource::from((&io, &smc));

    assert!(normalized.external_connected);
}

#[test]
fn local_normalized_resource_exposes_battery_voltage_in_volts() {
    let mut io = ioregistry_with_adapter_efficiency_loss(Some(0));
    io.apple_raw_battery_voltage = Some(12_345);
    let smc = SMCPowerData::default();
    let normalized = NormalizedResource::from((&io, &smc));

    assert!((normalized.battery_voltage - 12.345).abs() < f32::EPSILON);
}

#[test]
fn remote_normalized_resource_efficiency_loss_is_frontend_facing_watts() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(1500));
    let normalized = NormalizedResource::from(&io);

    assert!((normalized.efficiency_loss - 1.5).abs() < f32::EPSILON);
}

#[test]
fn local_normalized_resource_efficiency_loss_is_frontend_facing_watts() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(1500));
    let smc = SMCPowerData::default();
    let normalized = NormalizedResource::from((&io, &smc));

    assert!((normalized.efficiency_loss - 1.5).abs() < f32::EPSILON);
}

#[test]
fn present_zero_efficiency_loss_remains_zero_for_compatibility() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(0));
    let normalized = NormalizedResource::from(&io);

    assert_eq!(normalized.efficiency_loss, 0.0);
}

#[test]
fn local_normalized_resource_preserves_negative_measured_battery_flow() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(0));
    let smc = SMCPowerData {
        battery_rate: -8.0,
        delivery_rate: 4.0,
        system_total: 10.0,
        ..Default::default()
    };
    let normalized = NormalizedResource::from((&io, &smc));

    assert_eq!(normalized.battery_power, -8.0);
}

#[test]
fn local_normalized_resource_prefers_measured_battery_rate_over_derived_flow() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(0));
    let smc = SMCPowerData {
        battery_rate: 3.0,
        delivery_rate: 20.0,
        system_total: 10.0,
        ..Default::default()
    };
    let normalized = NormalizedResource::from((&io, &smc));

    assert_eq!(normalized.battery_power, 3.0);
}

#[test]
fn local_normalized_resource_uses_derived_flow_when_measured_battery_rate_is_stale_near_zero() {
    let io = ioregistry_with_adapter_efficiency_loss(Some(0));
    let smc = SMCPowerData {
        battery_rate: 0.5,
        delivery_rate: 75.7,
        system_total: 10.4,
        ..Default::default()
    };
    let normalized = NormalizedResource::from((&io, &smc));

    assert!((normalized.battery_power - 65.3).abs() < 0.01);
}
