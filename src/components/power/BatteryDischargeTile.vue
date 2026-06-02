<script setup lang="ts">
import type { ChargeSession, DischargeSession } from '@/composables/usePower'
import type { PowerMode } from '@/composables/usePowerMode'
import PowerLineIcon from '@/components/power/PowerLineIcon.vue'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const minTrendPoints = 4

const props = defineProps<{
  mode: PowerMode
  currentLevel?: number
  timeRemainSeconds?: number
  currentSession?: DischargeSession | null
  lastSession?: DischargeSession | null
  currentChargeSession?: ChargeSession | null
  lastChargeSession?: ChargeSession | null
  levelTrend?: number[]
}>()

const activeSession = computed(() => {
  if (props.mode === 'battery')
    return props.currentSession

  if (props.mode === 'charging')
    return props.currentChargeSession

  return props.lastChargeSession ?? props.lastSession
})

const title = computed(() => {
  if (props.mode === 'battery')
    return t('flow.current_discharge')

  if (props.mode === 'charging')
    return t('flow.current_charge')

  if (props.lastChargeSession)
    return t('flow.last_charge')

  if (props.lastSession)
    return t('flow.last_discharge')

  return t('flow.battery_level')
})

const displayLevel = computed(() => {
  if (isFiniteNumber(props.currentLevel))
    return Math.round(props.currentLevel).toString()

  if (activeSession.value)
    return Math.round(activeSession.value.toLevel).toString()

  return t('flow.calculating')
})

const runtimeLabel = computed(() => {
  if (props.mode === 'charged')
    return t('flow.idle')

  if (props.mode !== 'battery' && props.mode !== 'charging')
    return t('flow.calculating')

  if (!isFiniteNumber(props.timeRemainSeconds) || props.timeRemainSeconds <= 0)
    return t('flow.calculating')

  return formatCompactDuration(props.timeRemainSeconds)
})

const runtimeCaption = computed(() => {
  if (props.mode === 'charging')
    return t('flow.estimated_to_full')

  if (props.mode === 'charged')
    return t('flow.battery_idle')

  return t('flow.estimated_left')
})

const sessionDurationLabel = computed(() => {
  if (props.mode === 'charging')
    return sessionElapsedLabel(activeSession.value, t('flow.charging_now'))

  if (props.mode === 'charged')
    return activeSession.value ? sessionElapsedLabel(activeSession.value, t('flow.last_charge')) : t('flow.running_on_adapter')

  const session = activeSession.value
  if (!session)
    return props.mode === 'battery' ? t('flow.waiting_discharge_data') : t('flow.waiting_discharge_session')

  const end = session.endedAt ?? Date.now()
  const seconds = Math.max(0, Math.round((end - session.startedAt) / 1000))
  if (props.mode === 'battery')
    return `${t('flow.since_unplugged')} · ${formatCompactDuration(seconds)}`

  return `${t('flow.last_session')} · ${formatCompactDuration(seconds)}`
})

const trendValues = computed(() => {
  const sessionValues = activeSession.value?.samples
    .map(sample => sample.batteryLevel)
    .filter(isFiniteNumber) ?? []

  if (sessionValues.length >= minTrendPoints)
    return sessionValues

  if (props.mode === 'charging' || props.mode === 'charged') {
    const levelTrend = props.levelTrend?.filter(isFiniteNumber) ?? []
    if (levelTrend.length >= minTrendPoints)
      return levelTrend
  }

  return []
})

const sparklinePoints = computed(() => {
  const values = trendValues.value
  if (values.length < minTrendPoints)
    return ''

  const width = 188
  const height = 48
  return values
    .map((value, index) => {
      const clamped = Math.min(100, Math.max(0, value))
      const x = values.length === 1 ? width : (index / (values.length - 1)) * width
      const y = height - (clamped / 100) * (height - 8) - 4
      return `${x.toFixed(1)},${y.toFixed(1)}`
    })
    .join(' ')
})

const lastSparklinePoint = computed(() => {
  const lastPoint = sparklinePoints.value.split(' ').filter(Boolean).at(-1)
  if (!lastPoint)
    return undefined

  const [x, y] = lastPoint.split(',').map(Number)
  if (!isFiniteNumber(x) || !isFiniteNumber(y))
    return undefined

  return { x, y }
})

function formatCompactDuration(seconds: number) {
  const totalMinutes = Math.max(0, Math.round(seconds / 60))
  const hours = Math.floor(totalMinutes / 60)
  const minutes = totalMinutes % 60

  if (hours > 0)
    return `${hours}h ${minutes}m`

  return `${minutes}m`
}

function sessionElapsedLabel(session: ChargeSession | DischargeSession | null | undefined, fallback: string) {
  if (!session)
    return fallback

  const end = session.endedAt ?? Date.now()
  const seconds = Math.max(0, Math.round((end - session.startedAt) / 1000))
  return `${fallback} · ${formatCompactDuration(seconds)}`
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}
</script>

<template>
  <div class="battery-discharge-tile rounded-xl border bg-background/75 p-4 shadow-sm">
    <div class="flex items-center gap-2 truncate text-xs font-semibold text-foreground">
      <PowerLineIcon kind="battery" class="size-[18px] text-emerald-500" />
      <span class="truncate">{{ title }}</span>
    </div>

    <div class="mt-3 flex items-start justify-between gap-4">
      <div class="min-w-0">
        <div class="flex items-baseline gap-1">
          <span class="font-mono text-3xl font-semibold tracking-tight text-emerald-600 tabular-nums dark:text-emerald-300">
            {{ displayLevel }}
          </span>
          <span class="text-xs font-semibold text-muted-foreground">%</span>
        </div>
        <div class="mt-0.5 text-[11px] text-muted-foreground">
          {{ $t('flow.remaining') }}
        </div>
      </div>

      <div class="min-w-0 border-l pl-4 text-right">
        <div class="truncate font-mono text-lg font-semibold tabular-nums">
          {{ runtimeLabel }}
        </div>
        <div class="mt-0.5 truncate text-[11px] text-muted-foreground">
          {{ runtimeCaption }}
        </div>
      </div>
    </div>

    <div class="battery-level-chart mt-2 grid grid-cols-[30px_minmax(0,1fr)] items-center gap-1">
      <div class="grid h-12 grid-rows-3 text-right text-[10px] leading-none text-muted-foreground/70">
        <span>100</span>
        <span class="self-center">50</span>
        <span class="self-end">0</span>
      </div>

      <svg
        class="h-12 w-full overflow-visible"
        viewBox="0 0 188 48"
        preserveAspectRatio="none"
        aria-hidden="true"
      >
        <line x1="0" y1="4" x2="188" y2="4" stroke="currentColor" class="text-muted/80" />
        <line x1="0" y1="24" x2="188" y2="24" stroke="currentColor" class="text-muted/80" />
        <line x1="0" y1="44" x2="188" y2="44" stroke="currentColor" class="text-muted/80" />
        <polyline
          v-if="sparklinePoints"
          :points="sparklinePoints"
          fill="none"
          stroke="#22c55e"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          opacity="0.9"
        />
        <circle
          v-if="lastSparklinePoint"
          r="2.5"
          :cx="lastSparklinePoint.x"
          :cy="lastSparklinePoint.y"
          fill="#22c55e"
          stroke="white"
          stroke-width="1.5"
        />
      </svg>
    </div>

    <div class="mt-2 truncate text-xs text-muted-foreground">
      {{ sessionDurationLabel }}
    </div>
  </div>
</template>

<style scoped>
.battery-discharge-tile {
  container-type: inline-size;
  min-width: 0;
}

@container (max-width: 360px) {
  .battery-discharge-tile {
    padding: 12px;
  }

  .battery-level-chart {
    grid-template-columns: 26px minmax(0, 1fr);
  }
}
</style>
