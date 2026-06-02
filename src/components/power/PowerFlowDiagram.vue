<script setup lang="ts">
import PowerLineIcon from '@/components/power/PowerLineIcon.vue'
import { PlugZap, Zap } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const power = usePower()
const powerMode = usePowerMode()

const formatter = new Intl.NumberFormat('en-US', {
  maximumFractionDigits: 1,
  minimumFractionDigits: 1,
})

const idleThreshold = 0.05
const minTrendPoints = 4



const adapterInput = computed<number | undefined>(() => {
  if (!isFiniteNumber(power.value.systemIn) || !isFiniteNumber(power.value.efficiencyLoss))
    return undefined

  return power.value.systemIn + power.value.efficiencyLoss
})

const batteryMagnitude = computed(() => isFiniteNumber(power.value.batteryPower) ? Math.abs(power.value.batteryPower) : undefined)
const hasAdapterInput = computed(() => isFiniteNumber(adapterInput.value) && adapterInput.value > idleThreshold)
const isBatteryMode = computed(() => powerMode.value === 'battery')
const isChargingMode = computed(() => powerMode.value === 'charging')

const modeLabel = computed(() => {
  if (isBatteryMode.value)
    return t('flow.mode_battery')
  if (isChargingMode.value)
    return t('flow.mode_charging')
  return t('flow.mode_charged')
})

const inputNode = computed(() => {
  if (isBatteryMode.value) {
    return {
      title: t('flow.battery_out'),
      value: isFiniteNumber(batteryMagnitude.value) && batteryMagnitude.value > idleThreshold
        ? watts(batteryMagnitude.value)
        : watts(power.value.systemLoad),
      unit: isFiniteNumber(batteryMagnitude.value) || isFiniteNumber(power.value.systemLoad) ? 'W' : '',
      caption: t('flow.battery_total_out'),
      iconKind: 'battery' as const,
      accent: 'text-emerald-500',
    }
  }

  return {
    title: t('flow.adapter_in'),
    value: hasAdapterInput.value ? watts(adapterInput.value) : t('flow.calculating'),
    unit: hasAdapterInput.value ? 'W' : '',
    caption: t('flow.adapter_in_desc'),
    icon: PlugZap,
    accent: 'text-blue-500',
  }
})

const systemNode = computed(() => ({
  title: t('flow.system'),
  value: watts(power.value.systemLoad),
  unit: isFiniteNumber(power.value.systemLoad) ? 'W' : '',
  caption: t('flow.system_use'),
  iconKind: 'system' as const,
  accent: 'text-sky-500',
}))

const batteryOutputWatts = computed(() => {
  if (isFiniteNumber(batteryMagnitude.value) && batteryMagnitude.value > idleThreshold)
    return batteryMagnitude.value
  if (isFiniteNumber(power.value.systemLoad) && power.value.systemLoad > idleThreshold)
    return power.value.systemLoad
  return undefined
})

const screenWatts = computed(() => {
  if (isFiniteNumber(power.value.brightnessPower) && power.value.brightnessPower > idleThreshold)
    return power.value.brightnessPower
  return undefined
})

const socSystemWatts = computed(() => {
  if (isFiniteNumber(power.value.heatpipePower) && power.value.heatpipePower > idleThreshold) {
    return {
      value: power.value.heatpipePower,
      source: 'SoC estimate',
    }
  }

  return undefined
})

const derivedSystemWatts = computed(() => {
  if (!isFiniteNumber(batteryOutputWatts.value) || !isFiniteNumber(screenWatts.value) || !socSystemWatts.value)
    return undefined

  return Math.max(0, batteryOutputWatts.value - screenWatts.value - socSystemWatts.value.value)
})


const estimatedRuntime = computed(() => {
  const timeRemain = power.value.timeRemain
  if (!timeRemain || typeof timeRemain.secs !== 'number')
    return t('flow.calculating')

  const secs = timeRemain.secs
  // If the secs is too large (e.g. u64::MAX representing system calculating state) or <= 0
  if (secs <= 0 || secs > 24 * 3600)
    return t('flow.calculating')

  const hours = secs / 3600
  return formatRuntime(hours)
})


const dischargingOutputNode = computed(() => ({
  title: t('flow.battery_total_out'),
  value: watts(batteryOutputWatts.value),
  unit: isFiniteNumber(batteryOutputWatts.value) ? 'W' : '',
  caption: t('flow.battery_total_out'),
  iconKind: 'battery' as const,
  accent: 'text-emerald-500',
}))

const screenNode = computed(() => ({
  title: t('flow.screen_power'),
  value: watts(screenWatts.value),
  unit: isFiniteNumber(screenWatts.value) ? 'W' : '',
  percent: percentOf(screenWatts.value, batteryOutputWatts.value),
  caption: isFiniteNumber(screenWatts.value) ? t('flow.screen_desc') : t('flow.calculating'),
  iconKind: 'screen' as const,
  accent: 'text-blue-500',
  trust: isFiniteNumber(screenWatts.value) ? 'estimated' as const : 'unavailable' as const,
}))

const socSystemNode = computed(() => ({
  title: t('flow.heatpipe_power'),
  value: watts(socSystemWatts.value?.value),
  unit: isFiniteNumber(socSystemWatts.value?.value) ? 'W' : '',
  percent: percentOf(socSystemWatts.value?.value, batteryOutputWatts.value),
  caption: socSystemWatts.value ? t('flow.soc_desc') : t('flow.calculating'),
  iconKind: 'soc' as const,
  accent: 'text-violet-500',
  trust: socSystemWatts.value ? 'estimated' as const : 'unavailable' as const,
}))

const derivedSystemNode = computed(() => ({
  title: t('flow.system'),
  value: watts(derivedSystemWatts.value),
  unit: isFiniteNumber(derivedSystemWatts.value) ? 'W' : '',
  percent: percentOf(derivedSystemWatts.value, batteryOutputWatts.value),
  caption: t('flow.system_desc'),
  iconKind: 'system' as const,
  accent: 'text-amber-500',
  trust: isFiniteNumber(derivedSystemWatts.value) ? 'derived' as const : 'unavailable' as const,
  trend: power.value.statistics.map(item => item['Derived System Power']).filter(isFiniteNumber).slice(-12),
}))

const dischargeChildren = computed(() => [
  { ...screenNode.value, trend: power.value.statistics.map(item => item['Screen Power']).filter(isFiniteNumber).slice(-12) },
  { ...socSystemNode.value, trend: power.value.statistics.map(item => item['SoC/System Power']).filter(isFiniteNumber).slice(-12) },
  derivedSystemNode.value,
])

const outputChildren = computed(() => {
  if (isChargingMode.value && batteryNode.value)
    return [systemNode.value, batteryNode.value]

  return [systemNode.value]
})

const primaryConsumer = computed(() => {
  const available = dischargeChildren.value
    .filter(node => isFiniteNumber(node.percent))
    .sort((a, b) => (b.percent ?? 0) - (a.percent ?? 0))

  return available[0]
})

const batteryNode = computed(() => {
  if (!isChargingMode.value)
    return undefined

  if (!isFiniteNumber(batteryMagnitude.value)) {
    return {
      title: t('flow.battery_in'),
      value: power.value.isCharging ? t('flow.calculating') : t('flow.calculating'),
      unit: '',
      caption: power.value.isCharging ? t('flow.charging_now') : t('flow.mode_charged'),
      iconKind: 'battery' as const,
      accent: 'text-emerald-500',
    }
  }

  if (batteryMagnitude.value <= idleThreshold) {
    return {
      title: t('flow.battery_in'),
      value: power.value.isCharging ? t('flow.calculating') : t('flow.calculating'),
      unit: '',
      caption: power.value.isCharging ? t('flow.charging_now') : t('flow.mode_charged'),
      iconKind: 'battery' as const,
      accent: 'text-emerald-500',
    }
  }

  return {
    title: t('flow.battery_in'),
    value: watts(batteryMagnitude.value),
    unit: 'W',
    caption: t('flow.charging_now'),
    iconKind: 'battery' as const,
    accent: 'text-emerald-500',
  }
})

function watts(value: number | undefined) {
  return isFiniteNumber(value) ? formatter.format(value) : t('flow.calculating')
}

function percentOf(value: number | undefined, total: number | undefined) {
  if (!isFiniteNumber(value) || !isFiniteNumber(total) || total <= idleThreshold)
    return undefined

  return Math.round((value / total) * 100)
}

function sparklinePoints(values: number[]) {
  if (values.length < minTrendPoints)
    return ''

  const max = Math.max(...values)
  const min = Math.min(...values)
  const span = Math.max(max - min, 0.1)

  return values
    .map((value, index) => {
      const x = (index / (values.length - 1)) * 100
      const y = 22 - ((value - min) / span) * 18
      return `${x.toFixed(1)},${y.toFixed(1)}`
    })
    .join(' ')
}


function formatRuntime(hours: number) {
  const wholeHours = Math.floor(hours)
  const minutes = Math.round((hours - wholeHours) * 60)

  if (wholeHours <= 0)
    return `${minutes} ${t('time.minute', minutes)}`

  return `${wholeHours}h ${minutes.toString().padStart(2, '0')}m`
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}
</script>

<template>
  <section class="power-flow-section min-w-0 rounded-2xl border bg-background/80 p-4 shadow-sm">
    <div class="mb-4 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Zap class="size-4 text-blue-500" />
        <h2 class="text-sm font-semibold">
          {{ $t('power_flow') }}
        </h2>
      </div>
      <div class="rounded-full border bg-muted/30 px-3 py-1 text-xs font-medium text-muted-foreground">
        {{ modeLabel }}
      </div>
    </div>

    <div v-if="isBatteryMode" class="power-flow-layout rounded-xl border bg-muted/15 p-4">
      <div class="flow-primary-card rounded-xl border bg-background/80 p-4 shadow-sm">
        <div class="flex items-center gap-2">
          <PowerLineIcon :kind="dischargingOutputNode.iconKind" class="size-[18px]" :class="dischargingOutputNode.accent" />
          <div class="text-xs font-medium text-muted-foreground">
            {{ dischargingOutputNode.title }}
          </div>
        </div>
        <div class="mt-4 font-mono text-[22px] font-semibold leading-none tabular-nums text-emerald-600 dark:text-emerald-300">
          {{ dischargingOutputNode.value }}
          <span v-if="dischargingOutputNode.unit" class="text-xs text-muted-foreground">{{ dischargingOutputNode.unit }}</span>
        </div>
        <div class="mt-2 text-[11px] text-muted-foreground">
          {{ dischargingOutputNode.caption }}
        </div>
        <div class="mt-4 grid gap-1 border-t pt-3 text-left text-[11px] text-muted-foreground">
          <div class="flex items-center justify-between gap-2">
            <span>{{ $t('flow.estimated_runtime') }}</span>
            <span class="font-mono font-semibold text-foreground">{{ estimatedRuntime }}</span>
          </div>

          <div class="flex items-center justify-between gap-2">
            <span>{{ $t('flow.primary_consumer') }}</span>
            <span class="font-semibold text-foreground">
              {{ primaryConsumer?.title ?? $t('flow.calculating') }}
              <span v-if="primaryConsumer?.percent !== undefined">{{ primaryConsumer.percent }}%</span>
            </span>
          </div>
        </div>
      </div>

      <div class="flow-split flow-split-compact">
        <svg
          class="h-full w-full overflow-visible"
          viewBox="0 0 56 340"
          preserveAspectRatio="none"
          aria-hidden="true"
        >
          <path
            class="flow-path flow-path-screen"
            d="M 0 170 C 18 170, 18 58, 38 46 C 43 43, 46 42, 48 42"
          />
          <path
            class="flow-path flow-path-system-use"
            d="M 0 170 C 18 170, 34 170, 48 170"
          />
          <path
            class="flow-path flow-path-system-derived"
            d="M 0 170 C 18 170, 18 282, 38 294 C 43 297, 46 298, 48 298"
          />
          <path class="flow-arrowhead flow-arrowhead-screen" d="M 48 37 L 56 42 L 48 47 z" />
          <path class="flow-arrowhead flow-arrowhead-system-use" d="M 48 165 L 56 170 L 48 175 z" />
          <path class="flow-arrowhead flow-arrowhead-system-derived" d="M 48 293 L 56 298 L 48 303 z" />

          <circle class="flow-dot flow-dot-screen" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 170 C 18 170, 18 58, 38 46 C 43 43, 46 42, 48 42"
            />
          </circle>
          <circle class="flow-dot flow-dot-system" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 170 C 18 170, 34 170, 48 170"
            />
          </circle>
          <circle class="flow-dot flow-dot-system-derived" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 170 C 18 170, 18 282, 38 294 C 43 297, 46 298, 48 298"
            />
          </circle>
        </svg>
      </div>

      <div class="consumer-stack grid min-w-0 gap-2">
        <div
          v-for="node in dischargeChildren"
          :key="node.title"
          class="flow-consumer-card min-w-0 rounded-xl border bg-background/80 p-3 shadow-sm"
        >
          <div class="flow-consumer-content flex h-full items-center gap-3">
            <div class="flow-consumer-info flex shrink-0 gap-2">
              <PowerLineIcon :kind="node.iconKind" class="mt-0.5 size-[18px] shrink-0" :class="node.accent" />
              <div class="min-w-0">
                <div class="text-sm font-semibold leading-tight">
                  {{ node.title }}
                </div>
                <div class="mt-1 truncate text-[11px] text-muted-foreground">
                  {{ node.caption }}
                </div>
              </div>
            </div>
            <svg class="flow-sparkline h-10 flex-1 overflow-visible" viewBox="0 0 100 24" preserveAspectRatio="none" aria-hidden="true">
              <polyline
                v-if="sparklinePoints(node.trend)"
                :points="sparklinePoints(node.trend)"
                fill="none"
                stroke="currentColor"
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                class="text-blue-500/70"
              />
            </svg>
            <div class="flow-consumer-value ml-auto shrink-0 text-right">
              <div class="font-mono text-[20px] font-semibold leading-none tabular-nums">
                {{ node.value }}
                <span v-if="node.unit" class="text-xs text-muted-foreground">{{ node.unit }}</span>
              </div>
              <div v-if="node.percent !== undefined" class="mt-1 text-[13px] font-semibold text-muted-foreground">
                {{ node.percent }}%
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="power-flow-layout rounded-xl border bg-muted/15 p-4">
      <div class="flow-primary-card rounded-xl border bg-background/80 p-4 shadow-sm">
        <div class="flex items-center gap-2">
          <component :is="inputNode.icon" class="size-[18px] stroke-[2.4]" :class="inputNode.accent" />
          <div class="text-xs font-medium text-muted-foreground">
            {{ inputNode.title }}
          </div>
        </div>
        <div class="mt-4 font-mono text-[22px] font-semibold leading-none tabular-nums">
          {{ inputNode.value }}
          <span v-if="inputNode.unit" class="text-xs text-muted-foreground">{{ inputNode.unit }}</span>
        </div>
        <div class="mt-2 text-[11px] text-muted-foreground">
          {{ inputNode.caption }}
        </div>
      </div>

      <div class="flow-split flow-split-plugged">
        <svg
          class="h-full w-full overflow-visible"
          viewBox="0 0 72 236"
          preserveAspectRatio="none"
          aria-hidden="true"
        >
          <path
            v-if="batteryNode"
            class="flow-path flow-path-system"
            d="M 0 118 C 22 118, 22 56, 46 48 C 54 46, 58 45, 62 45"
          />
          <path
            v-if="batteryNode"
            class="flow-path flow-path-battery"
            d="M 0 118 C 22 118, 22 180, 46 188 C 54 190, 58 191, 62 191"
          />
          <path
            v-else
            class="flow-path flow-path-system"
            d="M 0 118 C 22 118, 44 118, 62 118"
          />
          <path v-if="batteryNode" class="flow-arrowhead flow-arrowhead-system" d="M 62 40 L 72 45 L 62 50 z" />
          <path v-if="batteryNode" class="flow-arrowhead flow-arrowhead-battery" d="M 62 186 L 72 191 L 62 196 z" />
          <path v-else class="flow-arrowhead flow-arrowhead-system" d="M 62 113 L 72 118 L 62 123 z" />

          <circle v-if="batteryNode" class="flow-dot flow-dot-system" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 118 C 22 118, 22 56, 46 48 C 54 46, 58 45, 62 45"
            />
          </circle>
          <circle v-if="batteryNode" class="flow-dot flow-dot-battery" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 118 C 22 118, 22 180, 46 188 C 54 190, 58 191, 62 191"
            />
          </circle>
          <circle v-if="!batteryNode" class="flow-dot flow-dot-system" r="2.4">
            <animateMotion
              dur="1.8s"
              repeatCount="indefinite"
              path="M 0 118 C 22 118, 44 118, 62 118"
            />
          </circle>
        </svg>
      </div>

      <div class="consumer-stack grid min-w-0 gap-2">
        <div
          v-for="node in outputChildren"
          :key="node.title"
          class="flow-consumer-card min-w-0 rounded-xl border bg-background/80 p-3 shadow-sm"
        >
          <div class="flow-consumer-content flex h-full items-center justify-between gap-3">
            <div class="flex min-w-0 gap-2">
              <PowerLineIcon :kind="node.iconKind" class="mt-0.5 size-[18px] shrink-0" :class="node.accent" />
              <div class="min-w-0">
                <div class="text-sm font-semibold leading-tight">
                  {{ node.title === t('flow.battery_in') ? $t('flow.battery_charging') : $t('flow.system_use_label') }}
                </div>
                <div class="mt-1 truncate text-[11px] text-muted-foreground">
                  {{ node.caption }}
                </div>
              </div>
            </div>
            <div class="flow-consumer-value text-right">
              <div class="font-mono text-[20px] font-semibold leading-none tabular-nums" :class="node.title === 'Battery' ? 'text-emerald-600 dark:text-emerald-300' : ''">
                {{ node.value }}
                <span v-if="node.unit" class="text-xs text-muted-foreground">{{ node.unit }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.power-flow-section {
  container-type: inline-size;
}

.power-flow-layout {
  display: grid;
  grid-template-columns: minmax(220px, 360px) minmax(96px, 1fr) minmax(360px, 520px);
  align-items: stretch;
  gap: 12px;
  min-width: 0;
}

.flow-primary-card {
  min-width: 0;
  min-height: 220px;
}

.consumer-stack {
  min-width: 0;
  width: 100%;
}

.flow-consumer-card {
  height: 108px;
}

.flow-consumer-content {
  min-width: 0;
}

.flow-consumer-info {
  width: 126px;
  min-width: 0;
}

.flow-sparkline {
  min-width: 64px;
  max-width: 120px;
}

.flow-consumer-value {
  min-width: 66px;
}

.flow-split {
  align-self: center;
  position: relative;
  width: 100%;
  min-width: 72px;
}

.flow-split-compact {
  height: 340px;
}

.flow-split-plugged {
  height: 232px;
}

.flow-path {
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2.75;
}

.flow-arrowhead {
  stroke: none;
}

.flow-arrowhead-screen {
  fill: rgb(59 130 246 / 0.78);
}

.flow-arrowhead-system,
.flow-arrowhead-system-use {
  fill: rgb(14 165 233 / 0.78);
}

.flow-arrowhead-battery {
  fill: rgb(16 185 129 / 0.78);
}

.flow-arrowhead-system-derived {
  fill: rgb(245 158 11 / 0.78);
}

.flow-path-system {
  stroke: rgb(59 130 246 / 0.78);
}

.flow-path-system-use {
  stroke: rgb(14 165 233 / 0.78);
}

.flow-path-battery {
  stroke: rgb(16 185 129 / 0.78);
}

.flow-path-screen {
  stroke: rgb(59 130 246 / 0.78);
}

.flow-path-system-derived {
  stroke: rgb(245 158 11 / 0.78);
}

.flow-dot {
  display: none;
}

.flow-dot-screen {
  fill: rgb(147 197 253);
}

.flow-dot-system {
  fill: rgb(147 197 253);
}

.flow-dot-battery {
  fill: rgb(110 231 183);
}

.flow-dot-system-derived {
  fill: rgb(252 211 77);
}

@container (max-width: 900px) {
  .power-flow-layout {
    grid-template-columns: minmax(200px, 0.9fr) minmax(48px, 0.25fr) minmax(300px, 0.85fr);
    gap: 8px;
  }

  .flow-sparkline {
    max-width: 96px;
  }

  .flow-consumer-info {
    width: 118px;
  }

  .flow-split {
    display: block;
    min-width: 44px;
  }

  .flow-split-compact {
    height: 304px;
  }

  .flow-split-plugged {
    height: 208px;
  }
}

@container (max-width: 1500px) {
  .power-flow-section {
    padding: 14px;
  }

  .power-flow-layout {
    grid-template-columns: minmax(220px, 320px) minmax(76px, 1fr) minmax(340px, 480px);
    gap: 10px;
    padding: 14px;
  }

  .flow-primary-card {
    min-height: 204px;
    padding: 14px;
  }

  .flow-consumer-card {
    height: 96px;
    padding: 12px;
  }

  .flow-split {
    min-width: 64px;
  }

  .flow-split-compact {
    height: 304px;
  }

  .flow-split-plugged {
    height: 208px;
  }

  .flow-sparkline {
    max-width: 108px;
  }
}

@container (max-width: 1050px) {
  .power-flow-layout {
    grid-template-columns: minmax(200px, 0.95fr) minmax(52px, 0.25fr) minmax(300px, 0.8fr);
    gap: 8px;
  }

  .flow-sparkline {
    max-width: 96px;
  }

  .flow-consumer-info {
    width: 118px;
  }

  .flow-split {
    display: block;
    min-width: 48px;
  }
}

@container (max-width: 760px) {
  .power-flow-layout {
    grid-template-columns: 1fr;
    padding: 12px;
  }

  .flow-split {
    display: none;
  }

  .flow-primary-card {
    min-height: 0;
  }

  .flow-consumer-card {
    height: auto;
    min-height: 108px;
  }

  .flow-consumer-content {
    align-items: flex-start;
    flex-wrap: wrap;
  }

  .flow-consumer-info {
    width: auto;
    flex: 1 1 150px;
  }

  .flow-sparkline {
    order: 3;
    flex: 1 1 100%;
    width: 100%;
    max-width: none;
  }

  .flow-consumer-value {
    min-width: 64px;
  }
}

@media (prefers-reduced-motion: reduce) {
  .flow-dot {
    display: none;
  }
}
</style>
