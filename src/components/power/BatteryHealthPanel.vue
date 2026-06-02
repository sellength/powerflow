<script setup lang="ts">
import type { BatteryCondition } from '@/bindings'
import PowerLineIcon from '@/components/power/PowerLineIcon.vue'
import { Info } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const power = usePower()

const formatter = new Intl.NumberFormat('en-US', {
  maximumFractionDigits: 1,
  minimumFractionDigits: 1,
})

const systemMaximumCapacityPercent = computed(() => {
  const value = power.value.batteryHealth?.systemMaximumCapacityPercent?.value
  return typeof value === 'number' && Number.isFinite(value) ? value : undefined
})

const confidence = computed(() => {
  const snapshot = power.value.batteryHealth
  return snapshot?.confidence ? labelize(snapshot.confidence) : systemMaximumCapacityPercent.value === undefined ? 'unknown' : 'high'
})

const systemCondition = computed(() => {
  const condition = power.value.batteryHealth?.systemCondition
  return condition ? batteryConditionLabel(condition) : t('flow.calculating')
})

const maximumCapacityValue = computed(() => systemMaximumCapacityPercent.value === undefined ? t('flow.calculating') : formatter.format(systemMaximumCapacityPercent.value))
const rows = computed(() => [
  {
    label: t('flow.maximum_capacity'),
    value: maximumCapacityValue.value,
    unit: systemMaximumCapacityPercent.value === undefined ? '' : '%',
    badge: confidence.value,
  },
  {
    label: t('flow.battery_condition'),
    value: systemCondition.value,
    unit: '',
    badge: systemCondition.value === t('flow.calculating') ? 'unavailable' : '',
  },
  {
    label: t('flow.cycle_count'),
    value: power.value.cycleCount === undefined ? t('flow.calculating') : String(power.value.cycleCount),
    unit: '',
    badge: '',
  },
  {
    label: t('flow.temperature'),
    value: Number.isFinite(power.value.temperature) ? formatter.format(power.value.temperature) : t('flow.calculating'),
    unit: Number.isFinite(power.value.temperature) ? '°C' : '',
    badge: '',
  },
])

function labelize(value: string) {
  return value.replace(/([A-Z])/g, ' $1').trim().toLowerCase()
}

function batteryConditionLabel(condition: BatteryCondition) {
  switch (condition) {
    case 'normal':
      return t('flow.condition_normal')
    case 'serviceRecommended':
      return t('flow.condition_service')
    default:
      return t('flow.calculating')
  }
}
</script>

<template>
  <section class="battery-health-section rounded-2xl border bg-background/80 p-4 shadow-sm">
    <div class="mb-3 flex items-center gap-2">
      <PowerLineIcon kind="battery" class="size-[18px] text-emerald-500" />
      <h2 class="text-sm font-semibold">
        {{ $t('battery_health') }}
      </h2>
      <Info class="size-3.5 text-muted-foreground" />
    </div>

    <div class="overflow-hidden rounded-xl border bg-muted/15">
      <div
        v-for="row in rows"
        :key="row.label"
        class="battery-health-row flex min-h-10 items-center justify-between gap-4 border-b px-4 text-sm last:border-b-0"
      >
        <span class="text-muted-foreground">{{ row.label }}</span>
        <div class="flex items-center gap-2 font-mono font-semibold tabular-nums">
          <span>{{ row.value }}</span>
          <span v-if="row.unit" class="text-xs text-muted-foreground">{{ row.unit }}</span>
          <span
            v-if="row.badge"
            class="rounded-full border border-amber-500/20 bg-amber-500/10 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-amber-700 dark:text-amber-300"
          >
            {{ row.badge }}
          </span>
        </div>
      </div>
    </div>

    <p class="mt-3 text-xs text-muted-foreground">
      {{ $t('flow.health_footer_desc') }}
    </p>
  </section>
</template>

<style scoped>
.battery-health-section {
  container-type: inline-size;
}

@container (max-width: 520px) {
  .battery-health-section {
    padding: 14px;
  }

  .battery-health-row {
    align-items: flex-start;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
  }
}
</style>
