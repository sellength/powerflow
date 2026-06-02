use crate::model::UnitValue;

#[must_use]
pub fn adapter_efficiency_loss_from_milliwatts(value_mw: Option<i32>) -> Option<UnitValue> {
    value_mw.map(|value| UnitValue::watts(f64::from(value) / 1000.0))
}

#[must_use]
pub fn adapter_efficiency_loss_watts_for_compat(value_mw: Option<i32>) -> f32 {
    adapter_efficiency_loss_from_milliwatts(value_mw).map_or(0.0, |value| value.value as f32)
}

#[must_use]
pub fn battery_flow_watts_for_compat(
    measured_battery_rate_watts: Option<f32>,
    delivery_rate_watts: f32,
    system_total_watts: f32,
) -> f32 {
    let derived = delivery_rate_watts - system_total_watts;

    match measured_battery_rate_watts {
        Some(measured) if measured_is_inconsistent_with_balance(measured, derived) => derived,
        Some(measured) => measured,
        None => derived,
    }
}

fn measured_is_inconsistent_with_balance(measured: f32, derived: f32) -> bool {
    const NEAR_ZERO_MEASURED_WATTS: f32 = 1.0;
    const MEANINGFUL_DERIVED_WATTS: f32 = 5.0;

    measured.abs() <= NEAR_ZERO_MEASURED_WATTS && derived.abs() >= MEANINGFUL_DERIVED_WATTS
}
