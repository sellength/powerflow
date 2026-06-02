<script setup lang="ts">
import type { StatisticData } from '@/composables/usePower'
import CustomChartTooltip from '@/components/chart/CustomChartTooltip.vue'
import { Activity, Check, Plus } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const power = usePower()
const powerMode = usePowerMode()
const minTrendPoints = 4

const isBatteryMode = computed(() => powerMode.value === 'battery')

type HistoryPoint = {
  time: string
  'System Total': number
  'Battery Output': number
  'Screen'?: number
  'SoC/System'?: number
  'System'?: number
}

const chartData = shallowRef<HistoryPoint[]>([])

watch(
  [() => power.value.statistics.length, isBatteryMode],
  () => {
    chartData.value = buildChartData()
  },
  { immediate: true },
)

function buildChartData() {
  return power.value.statistics.map((item: StatisticData) => {
    const output = item['Battery Output'] ?? item['System Power']
    return {
      time: item.time,
      'System Total': item['System Power'],
      'Battery Output': output,
      'Screen': item['Screen Power'],
      'SoC/System': item['SoC/System Power'],
      'System': item['Derived System Power'],
    }
  })
}

type HistoryCategory = 'Battery Output' | 'System Total' | 'Screen' | 'SoC/System' | 'System'

const showOverlayMenu = ref(false)
const selectedOverlays = ref<HistoryCategory[]>(['Screen', 'SoC/System', 'System'])

const overlayOptions = computed(() => [
  { label: t('flow.screen_power'), category: 'Screen' as const },
  { label: t('flow.heatpipe_power'), category: 'SoC/System' as const },
  { label: t('flow.system'), category: 'System' as const },
])

const categoryColors: Record<HistoryCategory, string> = {
  'Battery Output': '#10b981',
  'System Total': '#2563eb',
  'Screen': '#3b82f6',
  'SoC/System': '#8b5cf6',
  'System': '#f59e0b',
}

const categories = computed<HistoryCategory[]>(() => {
  return selectedOverlays.value
})

const colors = computed(() => categories.value.map(category => categoryColors[category]))

const hasEnoughChartData = computed(() => {
  if (!categories.value.length)
    return false

  return categories.value.some((category) => {
    const validPoints = chartData.value.filter(point => Number.isFinite(point[category])).length
    return validPoints >= minTrendPoints
  })
})

const categoryDisplayNames = computed<Record<HistoryCategory, string>>(() => ({
  'Screen': t('flow.screen_power'),
  'SoC/System': t('flow.heatpipe_power'),
  'System': t('flow.system'),
  'Battery Output': t('flow.battery_out'),
  'System Total': t('flow.system_total'),
}))

const primaryLabel = computed(() => {
  if (!selectedOverlays.value.length)
    return t('flow.no_data_selected')
  return selectedOverlays.value.map(cat => categoryDisplayNames.value[cat]).join(' + ')
})

const overlayButtonLabel = computed(() => selectedOverlays.value.length
  ? t('flow.active_count', { count: selectedOverlays.value.length })
  : t('flow.add_overlay'))

function toggleOverlay(category: HistoryCategory) {
  selectedOverlays.value = selectedOverlays.value.includes(category)
    ? selectedOverlays.value.filter(item => item !== category)
    : [...selectedOverlays.value, category]
}

function yFormatter(value: number | Date) {
  return value instanceof Date ? '' : `${value}w`
}
</script>

<template>
  <section class="history-section rounded-2xl border bg-background/80 p-4 shadow-sm">
    <div class="mb-3 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Activity class="size-4 text-blue-500" />
        <h2 class="text-sm font-semibold">
          {{ $t('flow.history') }}
        </h2>
      </div>

      <div class="relative">
        <button
          class="inline-flex h-8 items-center gap-1 rounded-lg border bg-background/80 px-3 text-xs font-medium text-muted-foreground shadow-sm transition-colors hover:bg-muted/50"
          type="button"
          @click="showOverlayMenu = !showOverlayMenu"
        >
          <Plus class="size-3.5" />
          {{ overlayButtonLabel }}
        </button>

        <div
          v-if="showOverlayMenu"
          class="overlay-menu absolute right-0 top-10 z-20 w-56 rounded-xl border bg-background p-2 text-xs shadow-lg"
        >
          <button
            v-for="option in overlayOptions"
            :key="option.category"
            class="overlay-item"
            type="button"
            @click="toggleOverlay(option.category)"
          >
            <span>{{ option.label }}</span>
            <Check v-if="selectedOverlays.includes(option.category)" class="size-3.5 text-blue-500" />
          </button>
        </div>
      </div>
    </div>

    <div v-if="selectedOverlays.length" class="mb-2 inline-flex h-8 items-center rounded-lg border bg-muted/30 px-3 text-xs font-semibold">
      {{ primaryLabel }}
    </div>

    <Skeleton v-if="power.isLoading" class="history-chart h-[210px] w-full" />
    <LineChart
      v-else-if="hasEnoughChartData"
      class="history-chart h-[210px] w-full font-medium"
      index="time"
      :data="chartData"
      :categories="categories"
      :custom-tooltip="CustomChartTooltip"
      :colors="colors"
      :show-legend="false"
      :y-formatter="yFormatter"
      :duration="0"
    />
    <div
      v-else
      class="history-chart flex h-[210px] items-center justify-center rounded-xl border bg-muted/15 text-xs text-muted-foreground"
    >
      {{ $t('flow.calculating') }}
    </div>
  </section>
</template>

<style scoped>
.history-section {
  container-type: inline-size;
}

.overlay-item {
  display: flex;
  height: 32px;
  width: 100%;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  border-radius: 8px;
  padding: 0 10px;
  text-align: left;
  color: hsl(var(--foreground));
}

.overlay-item:hover {
  background: hsl(var(--muted) / 0.55);
}

@container (max-width: 520px) {
  .history-section {
    padding: 14px;
  }

  .history-chart {
    height: 170px;
  }
}
</style>
