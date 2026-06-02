<script setup lang="ts">
const props = withDefaults(defineProps<{
  title: string
  value: string
  unit?: string
  description: string
  trust: 'measured' | 'derived' | 'estimated' | 'unavailable'
  muted?: boolean
  accent?: 'blue' | 'green' | 'amber' | 'violet' | 'slate'
  trend?: number[]
  progress?: number
  scale?: 'auto' | 'percent'
}>(), {
  accent: 'blue',
  trend: () => [],
  scale: 'auto',
})

const minTrendPoints = 4

const accentClass = computed(() => {
  switch (props.accent) {
    case 'green':
      return {
        icon: 'text-emerald-500',
        value: props.muted ? '' : 'text-emerald-600 dark:text-emerald-300',
        stroke: '#22c55e',
      }
    case 'amber':
      return {
        icon: 'text-amber-500',
        value: props.muted ? '' : 'text-amber-700 dark:text-amber-300',
        stroke: '#f59e0b',
      }
    case 'violet':
      return {
        icon: 'text-violet-500',
        value: props.muted ? '' : 'text-violet-600 dark:text-violet-300',
        stroke: '#8b5cf6',
      }
    case 'slate':
      return {
        icon: 'text-muted-foreground',
        value: '',
        stroke: '#64748b',
      }
    default:
      return {
        icon: 'text-blue-500',
        value: props.muted ? '' : 'text-blue-600 dark:text-blue-300',
        stroke: '#3b82f6',
      }
  }
})

const sparklinePoints = computed(() => {
  const values = props.trend.filter(value => Number.isFinite(value))
  if (values.length < minTrendPoints)
    return ''

  const min = props.scale === 'percent' ? 0 : Math.min(...values)
  const max = props.scale === 'percent' ? 100 : Math.max(...values)
  const range = max - min || 1
  const width = 160
  const height = 34
  return values
    .map((value, index) => {
      const scaledValue = props.scale === 'percent'
        ? Math.min(100, Math.max(0, value))
        : value
      const x = values.length === 1 ? width : (index / (values.length - 1)) * width
      const y = height - ((scaledValue - min) / range) * (height - 8) - 4
      return `${x.toFixed(1)},${y.toFixed(1)}`
    })
    .join(' ')
})
</script>

<template>
  <div
    class="metric-tile rounded-xl border bg-background/75 p-4 shadow-sm"
    :class="{ 'text-muted-foreground': muted }"
  >
    <div class="metric-tile-header flex items-start gap-3">
      <div class="min-w-0">
        <div class="flex items-center gap-2 truncate text-xs font-semibold text-foreground">
          <span :class="accentClass.icon">
            <slot name="icon" />
          </span>
          <span class="truncate">{{ title }}</span>
        </div>
        <div class="metric-value-row mt-2 flex items-baseline gap-1">
          <span
            class="metric-value font-mono text-2xl font-semibold tabular-nums tracking-tight"
            :class="[accentClass.value, { 'text-xl': muted }]"
          >
            {{ value }}
          </span>
          <span v-if="unit" class="text-xs font-semibold text-muted-foreground">
            {{ unit }}
          </span>
        </div>
      </div>
    </div>

    <div v-if="progress !== undefined" class="metric-progress mt-5">
      <div class="h-2 rounded-full bg-muted">
        <div
          class="h-full rounded-full transition-[width] duration-300"
          :style="{ width: `${Math.min(100, Math.max(0, progress))}%`, backgroundColor: accentClass.stroke }"
        />
      </div>
    </div>
    <svg
      v-else
      class="metric-sparkline mt-4 h-9 w-full overflow-visible"
      viewBox="0 0 160 34"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <polyline
        v-if="sparklinePoints"
        :points="sparklinePoints"
        fill="none"
        :stroke="accentClass.stroke"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        opacity="0.9"
      />
    </svg>

    <div class="metric-description mt-3 truncate text-xs text-muted-foreground">
      {{ description }}
    </div>
  </div>
</template>

<style scoped>
.metric-tile {
  container-type: inline-size;
  min-width: 0;
}

@container (max-width: 360px) {
  .metric-tile {
    padding: 12px;
  }

  .metric-tile-header {
    gap: 8px;
  }

  .metric-value {
    font-size: 1.25rem;
    line-height: 1.75rem;
  }

  .metric-sparkline {
    height: 28px;
    margin-top: 10px;
  }

  .metric-progress {
    margin-top: 18px;
  }

  .metric-description {
    margin-top: 8px;
  }
}

@container (max-width: 260px) {
  .metric-tile-header {
    flex-wrap: wrap;
  }

  .metric-value-row {
    margin-top: 6px;
  }
}
</style>
