use crate::model::{
    BatteryCondition, BatteryHealthSnapshot, Confidence, SensorAvailability, SensorSource,
    UnitValue,
};

pub struct BatteryHealthInterpreter;

impl BatteryHealthInterpreter {
    #[must_use]
    pub fn interpret(
        raw_max_capacity_mah: Option<i32>,
        design_capacity_mah: Option<i32>,
        system_condition: Option<BatteryCondition>,
    ) -> BatteryHealthSnapshot {
        let (raw_capacity_health_percent, availability, confidence) =
            match (raw_max_capacity_mah, design_capacity_mah) {
                (None, _) | (_, None) => {
                    (None, SensorAvailability::MissingField, Confidence::Unknown)
                }
                (Some(max_capacity), Some(design_capacity))
                    if max_capacity <= 0 || design_capacity <= 0 =>
                {
                    (None, SensorAvailability::InvalidValue, Confidence::Unknown)
                }
                (Some(max_capacity), Some(design_capacity)) => (
                    Some(UnitValue::percent(
                        f64::from(max_capacity) / f64::from(design_capacity) * 100.0,
                    )),
                    SensorAvailability::Available,
                    Confidence::Medium,
                ),
            };

        BatteryHealthSnapshot {
            raw_capacity_health_percent,
            system_maximum_capacity_percent: None,
            system_condition,
            source: SensorSource::AppleSmartBatteryIoRegistry,
            confidence,
            availability,
            explanation: "Raw capacity health is calculated from max capacity divided by design capacity; it is separate from any Apple system-reported condition.".to_string(),
        }
    }
}
