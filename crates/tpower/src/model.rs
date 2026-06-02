use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Unit {
    Watts,
    Milliwatts,
    Percent,
    MilliampHours,
    Celsius,
    CycleCount,
}

impl Default for Unit {
    fn default() -> Self {
        Self::Percent
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct UnitValue {
    pub value: f64,
    pub unit: Unit,
}

impl UnitValue {
    #[must_use]
    pub fn watts(value: f64) -> Self {
        Self {
            value,
            unit: Unit::Watts,
        }
    }

    #[must_use]
    pub fn percent(value: f64) -> Self {
        Self {
            value,
            unit: Unit::Percent,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum BatteryCondition {
    Normal,
    ServiceRecommended,
    Unknown,
}

impl Default for BatteryCondition {
    fn default() -> Self {
        Self::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Confidence {
    High,
    Medium,
    Low,
    Unknown,
}

impl Default for Confidence {
    fn default() -> Self {
        Self::Unknown
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum SensorAvailability {
    Available,
    MissingField,
    InvalidValue,
}

impl Default for SensorAvailability {
    fn default() -> Self {
        Self::MissingField
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum SensorSource {
    AppleSmartBatteryIoRegistry,
    Unknown,
}

impl Default for SensorSource {
    fn default() -> Self {
        Self::Unknown
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct BatteryHealthSnapshot {
    pub raw_capacity_health_percent: Option<UnitValue>,
    pub system_maximum_capacity_percent: Option<UnitValue>,
    pub system_condition: Option<BatteryCondition>,
    pub source: SensorSource,
    pub confidence: Confidence,
    pub availability: SensorAvailability,
    pub explanation: String,
}
