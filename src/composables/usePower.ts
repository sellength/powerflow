import type { InterfaceType, NormalizedResource } from '@/bindings'
import type { Reactive } from 'vue'
import { events } from '@/bindings'
import { useDocumentVisibility } from '@vueuse/core'

import { computed, reactive } from 'vue'
import { useTab } from './useTab'

const MAX_STATISTICS_LENGTH = 300
const LOCAL_UPDATE_INTERVAL = 3
const DISCHARGE_SESSION_STORAGE_KEY = 'powerflow.dischargeSessions.v1'

export interface StatisticData {
  'time': string
  'timestamp': number
  'System Power': number
  'System In': number
  'Battery Level': number
  'Battery Output'?: number
  'Screen Power'?: number
  'SoC/System Power'?: number
  'Heatpipe Power'?: number
  'Derived System Power'?: number
}

export interface BatteryLevelSample {
  timestamp: number
  batteryLevel: number
}

export interface BatteryLevelSession {
  startedAt: number
  endedAt?: number
  fromLevel: number
  toLevel: number
  samples: BatteryLevelSample[]
}

export type DischargeSession = BatteryLevelSession
export type ChargeSession = BatteryLevelSession

interface RawPowerData {
  data: NormalizedResource
  statistics: StatisticData[]
  currentDischargeSession: DischargeSession | null
  lastDischargeSession: DischargeSession | null
  currentChargeSession: ChargeSession | null
  lastChargeSession: ChargeSession | null
}

interface StoredBatteryLevelSessions {
  currentDischargeSession: DischargeSession | null
  lastDischargeSession: DischargeSession | null
  currentChargeSession: ChargeSession | null
  lastChargeSession: ChargeSession | null
}

function trimStatistics(statistics: StatisticData[]) {
  if (statistics.length > MAX_STATISTICS_LENGTH)
    statistics.shift()
}

function positiveOrUndefined(value: number) {
  return Number.isFinite(value) && value > 0 ? value : undefined
}

function isBatteryPowerMode(data: NormalizedResource) {
  if (data.externalConnected === false)
    return true

  if (data.externalConnected === true)
    return false

  return !data.isCharging
}

function derivedSystemPower(data: NormalizedResource) {
  const isBattery = isBatteryPowerMode(data)
  const totalPower = isBattery ? Math.abs(data.batteryPower) : data.systemLoad
  const screenPower = positiveOrUndefined(data.brightnessPower)
  const socPower = positiveOrUndefined(data.heatpipePower)

  if (!Number.isFinite(totalPower) || screenPower === undefined || socPower === undefined)
    return undefined

  return Math.max(0, totalPower - screenPower - socPower)
}


function isChargingPowerMode(data: NormalizedResource) {
  if (data.externalConnected === true)
    return data.isCharging === true

  return data.externalConnected !== false && data.isCharging === true
}

function updateDischargeSession(target: RawPowerData, data: NormalizedResource) {
  if (!Number.isFinite(data.batteryLevel))
    return

  const now = Date.now()
  const batteryLevel = Math.max(0, Math.min(100, data.batteryLevel))

  if (isBatteryPowerMode(data)) {
    if (!target.currentDischargeSession) {
      target.currentDischargeSession = createBatteryLevelSession(now, batteryLevel)
      persistLocalBatteryLevelSessions(target)
      return
    }

    appendBatteryLevelSample(target.currentDischargeSession, now, batteryLevel)
    persistLocalBatteryLevelSessions(target)
    return
  }

  if (target.currentDischargeSession) {
    const session = target.currentDischargeSession
    session.endedAt = now
    session.toLevel = batteryLevel
    target.lastDischargeSession = session
    target.currentDischargeSession = null
    persistLocalBatteryLevelSessions(target)
  }
}

function updateChargeSession(target: RawPowerData, data: NormalizedResource) {
  if (!Number.isFinite(data.batteryLevel))
    return

  const now = Date.now()
  const batteryLevel = Math.max(0, Math.min(100, data.batteryLevel))

  if (isChargingPowerMode(data)) {
    if (!target.currentChargeSession) {
      target.currentChargeSession = createBatteryLevelSession(now, batteryLevel)
      persistLocalBatteryLevelSessions(target)
      return
    }

    appendBatteryLevelSample(target.currentChargeSession, now, batteryLevel)
    persistLocalBatteryLevelSessions(target)
    return
  }

  if (target.currentChargeSession) {
    const session = target.currentChargeSession
    session.endedAt = now
    session.toLevel = batteryLevel
    target.lastChargeSession = session
    target.currentChargeSession = null
    persistLocalBatteryLevelSessions(target)
  }
}

function createBatteryLevelSession(now: number, batteryLevel: number): BatteryLevelSession {
  return {
    startedAt: now,
    fromLevel: batteryLevel,
    toLevel: batteryLevel,
    samples: [{ timestamp: now, batteryLevel }],
  }
}

function appendBatteryLevelSample(session: BatteryLevelSession, now: number, batteryLevel: number) {
  const samples = session.samples
  const lastSample = samples[samples.length - 1]
  if (!lastSample || now - lastSample.timestamp >= 30_000 || lastSample.batteryLevel !== batteryLevel) {
    samples.push({ timestamp: now, batteryLevel })
    if (samples.length > MAX_STATISTICS_LENGTH)
      samples.shift()
  }

  session.toLevel = batteryLevel
}

function loadLocalBatteryLevelSessions(): StoredBatteryLevelSessions {
  if (typeof localStorage === 'undefined') {
    return {
      currentDischargeSession: null,
      lastDischargeSession: null,
      currentChargeSession: null,
      lastChargeSession: null,
    }
  }

  try {
    const raw = localStorage.getItem(DISCHARGE_SESSION_STORAGE_KEY)
    if (!raw) {
      return {
        currentDischargeSession: null,
        lastDischargeSession: null,
        currentChargeSession: null,
        lastChargeSession: null,
      }
    }

    const parsed = JSON.parse(raw) as Partial<StoredBatteryLevelSessions>
    return {
      currentDischargeSession: normalizeDischargeSession(parsed.currentDischargeSession),
      lastDischargeSession: normalizeDischargeSession(parsed.lastDischargeSession),
      currentChargeSession: normalizeDischargeSession(parsed.currentChargeSession),
      lastChargeSession: normalizeDischargeSession(parsed.lastChargeSession),
    }
  }
  catch {
    return {
      currentDischargeSession: null,
      lastDischargeSession: null,
      currentChargeSession: null,
      lastChargeSession: null,
    }
  }
}

function persistLocalBatteryLevelSessions(target: RawPowerData) {
  if (typeof localStorage === 'undefined')
    return

  localStorage.setItem(DISCHARGE_SESSION_STORAGE_KEY, JSON.stringify({
    currentDischargeSession: target.currentDischargeSession,
    lastDischargeSession: target.lastDischargeSession,
    currentChargeSession: target.currentChargeSession,
    lastChargeSession: target.lastChargeSession,
  }))
}

function normalizeDischargeSession(value: unknown): DischargeSession | null {
  if (!value || typeof value !== 'object')
    return null

  const session = value as Partial<DischargeSession>
  if (!Number.isFinite(session.startedAt) || !Number.isFinite(session.fromLevel) || !Number.isFinite(session.toLevel))
    return null

  const startedAt = session.startedAt as number
  const endedAt = Number.isFinite(session.endedAt) ? session.endedAt as number : undefined
  const fromLevel = session.fromLevel as number
  const toLevel = session.toLevel as number

  const samples = Array.isArray(session.samples)
    ? session.samples
        .filter(sample => Number.isFinite(sample.timestamp) && Number.isFinite(sample.batteryLevel))
        .map(sample => ({
          timestamp: sample.timestamp,
          batteryLevel: Math.max(0, Math.min(100, sample.batteryLevel)),
        }))
        .slice(-MAX_STATISTICS_LENGTH)
    : []

  if (!samples.length)
    return null

  return {
    startedAt,
    endedAt,
    fromLevel: Math.max(0, Math.min(100, fromLevel)),
    toLevel: Math.max(0, Math.min(100, toLevel)),
    samples,
  }
}

const storedBatteryLevelSessions = loadLocalBatteryLevelSessions()

const localPowerData: Reactive<RawPowerData> = reactive({
  data: {} as NormalizedResource,
  statistics: [],
  currentDischargeSession: storedBatteryLevelSessions.currentDischargeSession,
  lastDischargeSession: storedBatteryLevelSessions.lastDischargeSession,
  currentChargeSession: storedBatteryLevelSessions.currentChargeSession,
  lastChargeSession: storedBatteryLevelSessions.lastChargeSession,
})

let localUpdateCount = 0

events.powerTickEvent.listen(async ({ payload: { data } }) => {
  localPowerData.data = data
  updateDischargeSession(localPowerData, data)
  updateChargeSession(localPowerData, data)

  localUpdateCount++
  if (localUpdateCount < LOCAL_UPDATE_INTERVAL)
    return
  localUpdateCount = 0

  trimStatistics(localPowerData.statistics)

  localPowerData.statistics.push({
    'time': new Date().toLocaleTimeString(),
    'timestamp': Date.now(),
    'System Power': data.systemLoad,
    'System In': data.systemIn,
    'Battery Level': data.batteryLevel,
    'Battery Output': Math.abs(data.batteryPower),
    'Screen Power': data.brightnessPower,
    'SoC/System Power': positiveOrUndefined(data.heatpipePower) ?? positiveOrUndefined(data.systemLoad),
    'Heatpipe Power': data.heatpipePower,
    'Derived System Power': derivedSystemPower(data),
  })
})

events.devicePowerTickEvent.listen(({ payload: { data, udid } }) => {
  const deviceData = getOrCreateDeviceData(udid)
  deviceData.data = data

  const statistics = deviceData.statistics
  trimStatistics(statistics)

  const time = new Date(data.lastUpdate * 1000).toLocaleTimeString()

  if (!statistics.length || time !== statistics[statistics.length - 1]?.time) {
    statistics.push({
      time,
      timestamp: data.lastUpdate * 1000,
      'System Power': data.systemLoad,
      'System In': data.systemIn,
      'Battery Level': data.batteryLevel,
      'Battery Output': Math.abs(data.batteryPower),
    })
  }
})

export type RemotePowerData = RawPowerData & {
  name: string
  offline: boolean
  interface: Set<InterfaceType>
}

interface PowerData {
  local: RawPowerData
  remote: Record<string, RemotePowerData>
}

const power = reactive<PowerData>({
  local: localPowerData,
  remote: {},
})

function getOrCreateDeviceData(udid: string): RemotePowerData {
  if (!power.remote[udid]) {
    power.remote[udid] = {
      data: {} as NormalizedResource,
      statistics: [],
      currentDischargeSession: null,
      lastDischargeSession: null,
      currentChargeSession: null,
      lastChargeSession: null,
      name: '',
      offline: false,
      interface: new Set(),
    }
  }
  return power.remote[udid]
}

events.deviceEvent.listen(({ payload }) => {
  const deviceData = getOrCreateDeviceData(payload.udid)

  if (payload.action === 'Attached') {
    deviceData.interface.add(payload.interface)
    deviceData.offline = false
  }
  else if (payload.action === 'Detached') {
    deviceData.interface.delete(payload.interface)
  }
  if (deviceData.interface.size === 0) {
    deviceData.offline = true
  }
})

const vis = useDocumentVisibility()
const tab = useTab()

const currentPower = computed<RawPowerData>(() => {
  return tab.value === 'local' ? power.local : power.remote[tab.value] || {}
})

export function usePower() {
  return computed(() => ({
    ...currentPower.value.data,
    isLoading: Object.keys(currentPower.value.data).length === 0 || vis.value === 'hidden',
    isRemote: tab.value !== 'local',
    statistics: currentPower.value.statistics,
    currentDischargeSession: currentPower.value.currentDischargeSession,
    lastDischargeSession: currentPower.value.lastDischargeSession,
    currentChargeSession: currentPower.value.currentChargeSession,
    lastChargeSession: currentPower.value.lastChargeSession,
  }))
}

export function usePowerData() {
  return power
}

export function usePowerRaw() {
  return computed<
    RawPowerData & { isLocal: true } |
    RemotePowerData & { isLocal: false }
  >(() => {
    const isLocal = tab.value === 'local'
    return {
      ...isLocal ? currentPower.value : power.remote[tab.value],
      isLocal,
    } as any
  })
}
