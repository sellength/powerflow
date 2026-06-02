use tpower::{
    model::Unit,
    power::{adapter_efficiency_loss_from_milliwatts, battery_flow_watts_for_compat},
};

#[test]
fn adapter_efficiency_loss_converts_milliwatts_to_watts_once() {
    let loss = adapter_efficiency_loss_from_milliwatts(Some(1500))
        .expect("present adapter efficiency loss should normalize to watts");

    assert_eq!(loss.unit, Unit::Watts);
    assert!((loss.value - 1.5).abs() < f64::EPSILON);
}

#[test]
fn present_zero_adapter_efficiency_loss_remains_zero_watts() {
    let loss = adapter_efficiency_loss_from_milliwatts(Some(0))
        .expect("present zero adapter efficiency loss should remain an available zero");

    assert_eq!(loss.unit, Unit::Watts);
    assert_eq!(loss.value, 0.0);
}

#[test]
fn missing_adapter_efficiency_loss_does_not_become_fake_zero_watts() {
    let loss = adapter_efficiency_loss_from_milliwatts(None);

    assert_eq!(loss, None);
}

#[test]
fn measured_battery_flow_preserves_positive_charging_value() {
    let flow = battery_flow_watts_for_compat(Some(12.0), 20.0, 10.0);

    assert_eq!(flow, 12.0);
}

#[test]
fn measured_battery_flow_preserves_negative_discharging_value() {
    let flow = battery_flow_watts_for_compat(Some(-8.0), 0.0, 8.0);

    assert_eq!(flow, -8.0);
}

#[test]
fn measured_battery_rate_is_preferred_over_derived_fallback() {
    let flow = battery_flow_watts_for_compat(Some(3.0), 20.0, 10.0);

    assert_eq!(flow, 3.0);
}

#[test]
fn near_zero_measured_battery_rate_uses_meaningful_derived_charge_flow() {
    let flow = battery_flow_watts_for_compat(Some(0.5), 75.7, 10.4);

    assert!((flow - 65.3).abs() < 0.01);
}

#[test]
fn derived_battery_flow_fallback_preserves_negative_value() {
    let flow = battery_flow_watts_for_compat(None, 4.0, 10.0);

    assert_eq!(flow, -6.0);
}
