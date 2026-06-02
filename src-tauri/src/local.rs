use std::{
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{async_runtime, Manager, Runtime};
use tauri_plugin_pinia::ManagerExt;
use tauri_specta::Event;
use tokio::{select, sync::mpsc, time};
use tpower::{
    ffi::smc::{SMCConnection, SMCPowerData, SMCReadSensor},
    model::{BatteryCondition, Confidence, UnitValue},
    power_source::spawn_power_source_notification_watcher,
    provider::{get_mac_ioreg, NormalizedResource},
};

use crate::event::{PowerUpdatedEvent, PreferenceEvent, StatusBarItem, WindowLoadedEvent};

pub enum SenderMessage {
    ImmediateSend,
    PowerSourceChanged,
    ChangeInterval(Duration),
    ChangeStatusBarItem(StatusBarItem),
    StatusBarShowCharging(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalPowerMode {
    Battery,
    Charging,
    Charged,
}

#[derive(Debug, Clone, Default)]
struct SystemBatteryHealth {
    maximum_capacity_percent: Option<f64>,
    condition: Option<BatteryCondition>,
}

static SYSTEM_BATTERY_HEALTH: OnceLock<Arc<Mutex<Option<SystemBatteryHealth>>>> = OnceLock::new();

fn get_shared_battery_health() -> &'static Arc<Mutex<Option<SystemBatteryHealth>>> {
    SYSTEM_BATTERY_HEALTH.get_or_init(|| Arc::new(Mutex::new(None)))
}

#[derive(Debug, Clone, Default)]
struct SystemBatteryHealthCache;

impl SystemBatteryHealthCache {
    fn get(&mut self) -> Option<SystemBatteryHealth> {
        let shared = get_shared_battery_health();
        let val = shared.lock().unwrap();
        val.clone()
    }
}

impl LocalPowerMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Battery => "battery",
            Self::Charging => "charging",
            Self::Charged => "charged",
        }
    }
}

async fn read_system_battery_health_async() -> Option<SystemBatteryHealth> {
    let output = tokio::process::Command::new("system_profiler")
        .args(["SPPowerDataType", "-json"])
        .output()
        .await
        .ok()?;

    if !output.status.success() {
        return None;
    }

    parse_system_battery_health_json(&output.stdout)
}

fn parse_system_battery_health_json(bytes: &[u8]) -> Option<SystemBatteryHealth> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let items = value.get("SPPowerDataType")?.as_array()?;

    for item in items {
        let Some(health) = item.get("sppower_battery_health_info") else {
            continue;
        };

        let maximum_capacity_percent = health
            .get("sppower_battery_health_maximum_capacity")
            .and_then(serde_json::Value::as_str)
            .and_then(parse_percent);

        let condition = health
            .get("sppower_battery_health")
            .and_then(serde_json::Value::as_str)
            .map(system_battery_condition);

        return Some(SystemBatteryHealth {
            maximum_capacity_percent,
            condition,
        });
    }

    None
}

fn parse_percent(value: &str) -> Option<f64> {
    value.trim().trim_end_matches('%').parse::<f64>().ok()
}

fn system_battery_condition(value: &str) -> BatteryCondition {
    match value.trim().to_ascii_lowercase().as_str() {
        "normal" | "good" => BatteryCondition::Normal,
        "service recommended" | "servicerecommended" | "replace soon" | "replace now" => {
            BatteryCondition::ServiceRecommended
        }
        _ => BatteryCondition::Unknown,
    }
}

pub fn status_bar_text(
    smc: &SMCPowerData,
    status_bar_item: &StatusBarItem,
    show_charging: bool,
) -> f32 {
    if smc.is_charging() && show_charging {
        return smc.delivery_rate;
    }
    match status_bar_item {
        StatusBarItem::System => smc.system_total,
        StatusBarItem::Screen => smc.brightness,
        StatusBarItem::Heatpipe => smc.heatpipe,
    }
}

impl PowerUpdatedEvent {
    pub fn new(value: f32) -> Self {
        Self(format!("{:.1} w", value))
    }

    pub fn new_with(
        smc: &SMCPowerData,
        status_bar_item: &StatusBarItem,
        show_charging: bool,
    ) -> Self {
        Self::new(status_bar_text(smc, status_bar_item, show_charging))
    }
}

fn local_power_mode(resource: &NormalizedResource) -> LocalPowerMode {
    if !resource.external_connected {
        return LocalPowerMode::Battery;
    }

    if resource.is_charging {
        return LocalPowerMode::Charging;
    }

    LocalPowerMode::Charged
}

fn positive_or_none(value: f32) -> Option<f32> {
    if value.is_finite() && value > 0.0 {
        Some(value)
    } else {
        None
    }
}

fn derived_system_power(resource: &NormalizedResource) -> Option<f32> {
    let battery_output = resource.battery_power.abs();
    let screen_power = positive_or_none(resource.brightness_power)?;
    let soc_power = positive_or_none(resource.heatpipe_power)?;

    if !battery_output.is_finite() {
        return None;
    }

    Some((battery_output - screen_power - soc_power).max(0.0))
}

fn estimated_runtime(resource: &NormalizedResource) -> Option<f32> {
    let battery_output = resource.battery_power.abs();
    if battery_output <= 0.05 || !battery_output.is_finite() || resource.battery_voltage <= 0.0 {
        return None;
    }

    let remaining_wh = resource.current_capacity as f32 * resource.battery_voltage / 1000.0;
    Some(remaining_wh / battery_output)
}

fn consumption_level(battery_output: f32) -> &'static str {
    match battery_output {
        value if value < 6.0 => "excellent",
        value if value < 10.0 => "good",
        value if value < 18.0 => "moderate",
        value if value < 30.0 => "high",
        _ => "veryHigh",
    }
}

fn emit_power_snapshot<R: Runtime>(
    app: &tauri::AppHandle<R>,
    smc_conn: &mut SMCConnection,
    status_bar_item: &StatusBarItem,
    show_charging: bool,
    previous_mode: &mut Option<LocalPowerMode>,
    system_battery_health_cache: &mut SystemBatteryHealthCache,
    trigger: &'static str,
) {
    let smc = smc_conn.read_sensor();
    PowerUpdatedEvent::new_with(&smc, status_bar_item, show_charging)
        .emit(app)
        .unwrap();

    let io = get_mac_ioreg().unwrap();
    let mut resource: NormalizedResource = (&io, &smc).into();
    if let Some(system_health) = system_battery_health_cache.get() {
        if let Some(maximum_capacity_percent) = system_health.maximum_capacity_percent {
            resource.battery_health.system_maximum_capacity_percent =
                Some(UnitValue::percent(maximum_capacity_percent));
            resource.battery_health.confidence = Confidence::High;
            resource.battery_health.explanation =
                "Maximum capacity and battery condition are read from macOS system power diagnostics; raw capacity ratio is kept separately for diagnostics.".to_string();
        }

        if let Some(condition) = system_health.condition {
            resource.battery_health.system_condition = Some(condition);
        }
    }
    let new_mode = local_power_mode(&resource);
    let old_mode = previous_mode.replace(new_mode);
    let battery_watts = resource.battery_power;
    let battery_output = resource.battery_power.abs();
    let adapter_input = resource.system_in + resource.efficiency_loss;
    let screen_power = positive_or_none(resource.brightness_power);
    let soc_power = positive_or_none(resource.heatpipe_power);
    let system_power = derived_system_power(&resource);
    let estimated_runtime = estimated_runtime(&resource);
    let consumption_level = consumption_level(battery_output);
    let mode_switch_time_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis());

    log::debug!(
        target: "powerflow::power_state",
        "power state refresh refreshTrigger={} powerSource={} externalConnected={} isCharging={} batteryLevel={} systemMaximumCapacity={} adapterInput={:.2} batteryOutput={:.2} systemUse={:.2} screenPower={} socPower={} systemPower={} watts={:.2} estimatedRuntime={} consumptionLevel={} previousMode={} newMode={} modeSwitchTime={}",
        trigger,
        if resource.external_connected { "AC Power" } else { "Battery Power" },
        resource.external_connected,
        resource.is_charging,
        resource.battery_level,
        resource
            .battery_health
            .system_maximum_capacity_percent
            .map_or_else(|| "unavailable".to_string(), |value| format!("{:.1}%", value.value)),
        adapter_input,
        battery_output,
        resource.system_load,
        format_optional_watts(screen_power),
        format_optional_watts(soc_power),
        format_optional_watts(system_power),
        battery_watts,
        estimated_runtime.map_or_else(|| "unavailable".to_string(), |hours| format!("{hours:.2}h")),
        consumption_level,
        old_mode.map_or("unknown", LocalPowerMode::as_str),
        new_mode.as_str(),
        mode_switch_time_ms,
    );

    PowerTickEvent { data: resource }.emit(app).unwrap();
}

fn format_optional_watts(value: Option<f32>) -> String {
    value.map_or_else(|| "unavailable".to_string(), |watts| format!("{watts:.2}"))
}

#[derive(Serialize, Deserialize, Debug, Clone, Event, Type)]
#[serde(rename_all = "camelCase")]
pub struct PowerTickEvent {
    pub data: NormalizedResource,
}

pub fn start_sender<R: Runtime>(
    app: &impl Manager<R>,
    mut rx: mpsc::Receiver<SenderMessage>,
) -> async_runtime::JoinHandle<()> {
    let app = app.app_handle().clone();
    let mut smc_conn = SMCConnection::new("AppleSMC").unwrap();

    let mut timer = time::interval(Duration::from_millis(
        app.pinia()
            .try_get::<u64>("preference", "updateInterval")
            .unwrap_or(2000),
    ));
    let mut status_bar_item = app
        .pinia()
        .try_get::<StatusBarItem>("preference", "statusBarItem")
        .unwrap_or(StatusBarItem::System);
    let mut show_charging = app
        .pinia()
        .try_get::<bool>("preference", "showCharging")
        .unwrap_or(true);

    async_runtime::spawn(async move {
        let mut previous_mode = None;
        let mut system_battery_health_cache = SystemBatteryHealthCache;

        let shared_health = get_shared_battery_health().clone();
        async_runtime::spawn(async move {
            loop {
                if let Some(health) = read_system_battery_health_async().await {
                    let mut cache = shared_health.lock().unwrap();
                    *cache = Some(health);
                }
                time::sleep(Duration::from_secs(60)).await;
            }
        });

        loop {
            select! {
                _ = timer.tick() => {
                    emit_power_snapshot(
                        &app,
                        &mut smc_conn,
                        &status_bar_item,
                        show_charging,
                        &mut previous_mode,
                        &mut system_battery_health_cache,
                        "timer",
                    );
                }
                Some(msg) = rx.recv() => match msg {
                    SenderMessage::ImmediateSend => emit_power_snapshot(
                        &app,
                        &mut smc_conn,
                        &status_bar_item,
                        show_charging,
                        &mut previous_mode,
                        &mut system_battery_health_cache,
                        "manualRefresh",
                    ),
                    SenderMessage::PowerSourceChanged => emit_power_snapshot(
                        &app,
                        &mut smc_conn,
                        &status_bar_item,
                        show_charging,
                        &mut previous_mode,
                        &mut system_battery_health_cache,
                        "powerSourceNotification",
                    ),
                    SenderMessage::ChangeInterval(interval) => {
                        timer = time::interval(if interval < Duration::from_millis(500) {
                            log::warn!("interval is too small, set to 500ms");
                            Duration::from_millis(500)
                        } else {
                            interval
                        });
                    },
                    SenderMessage::ChangeStatusBarItem(item) => {
                        status_bar_item = item;
                        PowerUpdatedEvent::new_with(&smc_conn.read_sensor(), &status_bar_item, show_charging)
                            .emit(&app)
                            .unwrap();
                    },
                    SenderMessage::StatusBarShowCharging(show) => {
                        show_charging = show;
                        PowerUpdatedEvent::new_with(&smc_conn.read_sensor(), &status_bar_item, show_charging)
                            .emit(&app)
                            .unwrap();
                    }
                }
            }
        }
    })
}

pub fn setup_sender_with_events<R: Runtime>(app: &impl Manager<R>) {
    let app = app.app_handle();
    let (sender_tx, rx) = mpsc::channel(10);
    start_sender(app, rx);

    let tx = sender_tx.clone();
    spawn_power_source_notification_watcher(move || {
        if let Err(err) = tx.blocking_send(SenderMessage::PowerSourceChanged) {
            log::warn!("failed to queue power source notification refresh: {err}");
        }
    });

    // send an immediate update when the main window is loaded
    let tx = sender_tx.clone();
    WindowLoadedEvent::listen(app, move |_| {
        let tx = tx.clone();
        async_runtime::spawn(async move {
            tx.send(SenderMessage::ImmediateSend).await.unwrap();
        });
    });

    let tx = sender_tx.clone();
    PreferenceEvent::listen(app, move |event| {
        if let Some(msg) = match event.payload {
            PreferenceEvent::UpdateInterval(interval) => Some(SenderMessage::ChangeInterval(
                Duration::from_millis(interval.into()),
            )),
            PreferenceEvent::StatusBarItem(item) => Some(SenderMessage::ChangeStatusBarItem(item)),
            PreferenceEvent::StatusBarShowCharging(show) => {
                Some(SenderMessage::StatusBarShowCharging(show))
            }
            PreferenceEvent::Language(_) => {
                // No need to send, perform some menu refreshing
                None
            }
            _ => None,
        } {
            let tx = tx.clone();
            async_runtime::spawn(async move {
                tx.send(msg).await.unwrap();
            });
        }
    });
}
