use tpower::health::BatteryHealthInterpreter;
use tpower::model::{BatteryCondition, SensorAvailability, Unit};

#[test]
fn valid_max_and_design_capacity_gives_expected_percent() {
    let snapshot = BatteryHealthInterpreter::interpret(Some(4800), Some(5000), None);

    let health = snapshot
        .raw_capacity_health_percent
        .expect("valid capacities should produce a raw capacity health percent");

    assert_eq!(health.unit, Unit::Percent);
    assert!((health.value - 96.0).abs() < f64::EPSILON);
    assert_eq!(snapshot.availability, SensorAvailability::Available);
}

#[test]
fn missing_design_capacity_does_not_produce_health_percent() {
    let snapshot = BatteryHealthInterpreter::interpret(Some(4800), None, None);

    assert_eq!(snapshot.raw_capacity_health_percent, None);
    assert_eq!(snapshot.availability, SensorAvailability::MissingField);
}

#[test]
fn missing_max_capacity_does_not_produce_health_percent() {
    let snapshot = BatteryHealthInterpreter::interpret(None, Some(5000), None);

    assert_eq!(snapshot.raw_capacity_health_percent, None);
    assert_eq!(snapshot.availability, SensorAvailability::MissingField);
}

#[test]
fn zero_design_capacity_is_invalid() {
    let snapshot = BatteryHealthInterpreter::interpret(Some(4800), Some(0), None);

    assert_eq!(snapshot.raw_capacity_health_percent, None);
    assert_eq!(snapshot.availability, SensorAvailability::InvalidValue);
}

#[test]
fn zero_max_capacity_is_invalid() {
    let snapshot = BatteryHealthInterpreter::interpret(Some(0), Some(5000), None);

    assert_eq!(snapshot.raw_capacity_health_percent, None);
    assert_eq!(snapshot.availability, SensorAvailability::InvalidValue);
}

#[test]
fn negative_capacity_values_are_invalid() {
    let negative_max = BatteryHealthInterpreter::interpret(Some(-1), Some(5000), None);
    let negative_design = BatteryHealthInterpreter::interpret(Some(4800), Some(-1), None);

    assert_eq!(negative_max.raw_capacity_health_percent, None);
    assert_eq!(negative_max.availability, SensorAvailability::InvalidValue);
    assert_eq!(negative_design.raw_capacity_health_percent, None);
    assert_eq!(
        negative_design.availability,
        SensorAvailability::InvalidValue
    );
}

#[test]
fn explanation_distinguishes_raw_capacity_ratio_from_system_condition() {
    let snapshot =
        BatteryHealthInterpreter::interpret(Some(4800), Some(5000), Some(BatteryCondition::Normal));

    assert_eq!(snapshot.system_condition, Some(BatteryCondition::Normal));
    assert!(snapshot
        .explanation
        .contains("max capacity divided by design capacity"));
    assert!(snapshot.explanation.contains("separate from"));
    assert!(snapshot
        .explanation
        .contains("Apple system-reported condition"));
}
