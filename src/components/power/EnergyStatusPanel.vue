<script setup lang="ts">
import type { StatisticData } from '@/composables/usePower'
import BatteryDischargeTile from '@/components/power/BatteryDischargeTile.vue'
import PowerLineIcon from '@/components/power/PowerLineIcon.vue'
import { Info } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const power = usePower()
const powerMode = usePowerMode()

const formatter = new Intl.NumberFormat('en-US', {
  maximumFractionDigits: 1,
  minimumFractionDigits: 1,
})

const idleThreshold = 0.05

const batteryFlowAvailable = computed(() => isFiniteNumber(power.value.batteryPower))
const batteryFlowMagnitude = computed(() => batteryFlowAvailable.value ? Math.abs(power.value.batteryPower) : undefined)

const chargeState = computed(() => {
  if (powerMode.value === 'battery')
    return t('flow.mode_battery')
  if (powerMode.value === 'charging')
    return t('flow.mode_charging')
  return t('flow.mode_charged')
})

const trends = computed(() => {
  const statistics = power.value.statistics
  return {
    screen: statistics.map((item: StatisticData) => item['Screen Power']).filter(isFiniteNumber),
    soc: statistics.map((item: StatisticData) => item['SoC/System Power']).filter(isFiniteNumber),
    system: statistics.map((item: StatisticData) => item['Derived System Power']).filter(isFiniteNumber),
    batteryLevel: statistics.map((item: StatisticData) => item['Battery Level']).filter(isFiniteNumber),
  }
})

const totalPower = computed(() => {
  if (powerMode.value === 'battery' && isFiniteNumber(batteryFlowMagnitude.value) && batteryFlowMagnitude.value > idleThreshold)
    return batteryFlowMagnitude.value

  if (isFiniteNumber(power.value.systemLoad) && power.value.systemLoad > idleThreshold)
    return power.value.systemLoad

  return undefined
})

const screenPower = computed(() => {
  if (isFiniteNumber(power.value.brightnessPower) && power.value.brightnessPower > idleThreshold)
    return power.value.brightnessPower
  return undefined
})

const socPower = computed(() => {
  if (isFiniteNumber(power.value.heatpipePower) && power.value.heatpipePower > idleThreshold)
    return power.value.heatpipePower
  return undefined
})

const derivedSystemPower = computed(() => {
  if (!isFiniteNumber(totalPower.value) || !isFiniteNumber(screenPower.value) || !isFiniteNumber(socPower.value))
    return undefined

  return Math.max(0, totalPower.value - screenPower.value - socPower.value)
})

const screenTile = computed(() => ({
  title: t('flow.screen'),
  value: watts(screenPower.value),
  unit: isFiniteNumber(screenPower.value) ? 'W' : '',
  description: isFiniteNumber(screenPower.value) ? t('flow.screen_desc') : t('flow.screen_unavailable'),
  trust: isFiniteNumber(screenPower.value) ? 'estimated' as const : 'unavailable' as const,
  muted: !isFiniteNumber(screenPower.value),
  trend: trends.value.screen,
  scale: 'auto' as const,
  accent: 'blue' as const,
  iconKind: 'screen' as const,
}))

const socTile = computed(() => ({
  title: t('flow.soc'),
  value: watts(socPower.value),
  unit: isFiniteNumber(socPower.value) ? 'W' : '',
  description: isFiniteNumber(socPower.value) ? t('flow.soc_desc') : t('flow.soc_unavailable'),
  trust: isFiniteNumber(socPower.value) ? 'estimated' as const : 'unavailable' as const,
  muted: !isFiniteNumber(socPower.value),
  trend: trends.value.soc,
  scale: 'auto' as const,
  accent: 'violet' as const,
  iconKind: 'soc' as const,
}))

const systemTile = computed(() => ({
  title: t('flow.system'),
  value: watts(derivedSystemPower.value),
  unit: isFiniteNumber(derivedSystemPower.value) ? 'W' : '',
  description: isFiniteNumber(derivedSystemPower.value) ? t('flow.system_desc') : t('flow.system_unavailable'),
  trust: isFiniteNumber(derivedSystemPower.value) ? 'derived' as const : 'unavailable' as const,
  muted: !isFiniteNumber(derivedSystemPower.value),
  trend: trends.value.system,
  scale: 'auto' as const,
  accent: 'amber' as const,
  iconKind: 'system' as const,
}))

const statusTiles = computed(() => [
  screenTile.value,
  socTile.value,
  systemTile.value,
])

function watts(value: number | undefined) {
  return isFiniteNumber(value) ? formatter.format(value) : t('flow.calculating')
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value)
}
</script>

<template>
  <section
    v-if="!power.isLoading && !power.isRemote"
    class="energy-status-section rounded-2xl border bg-background/80 p-4 shadow-sm"
  >
    <div class="energy-status-header mb-4 flex items-center justify-between gap-4">
      <div>
        <div class="flex items-center gap-2">
          <h2 class="text-sm font-semibold">
            {{ $t('flow.energy_status') }}
          </h2>
          <Info class="size-3.5 text-muted-foreground" />
        </div>
        <p class="mt-1 text-xs text-muted-foreground">
          {{ $t('flow.local_power_summary') }} · {{ chargeState }}
        </p>
      </div>
    </div>

    <div class="energy-status-grid">
      <MetricTile
        v-for="tile in statusTiles"
        :key="tile.title"
        :title="tile.title"
        :value="tile.value"
        :unit="tile.unit"
        :description="tile.description"
        :trust="tile.trust"
        :muted="tile.muted"
        :trend="tile.trend"
        :scale="tile.scale"
        :accent="tile.accent"
      >
        <template #icon>
          <PowerLineIcon :kind="tile.iconKind" class="size-[18px]" />
        </template>
      </MetricTile>

      <BatteryDischargeTile
        :mode="powerMode"
        :current-level="power.batteryLevel"
        :time-remain-seconds="power.timeRemain?.secs"
        :current-session="power.currentDischargeSession"
        :last-session="power.lastDischargeSession"
        :current-charge-session="power.currentChargeSession"
        :last-charge-session="power.lastChargeSession"
        :level-trend="trends.batteryLevel"
      />
    </div>
  </section>
</template>

<style scoped>
.energy-status-section {
  container-type: inline-size;
}

.energy-status-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
  min-width: 0;
}

@container (max-width: 1100px) {
  .energy-status-section {
    padding: 14px;
  }

  .energy-status-grid {
    gap: 10px;
  }
}

@container (max-width: 820px) {
  .energy-status-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@container (max-width: 560px) {
  .energy-status-section {
    padding: 12px;
  }

  .energy-status-header {
    align-items: flex-start;
  }

  .energy-status-grid {
    grid-template-columns: 1fr;
  }
}
</style>
