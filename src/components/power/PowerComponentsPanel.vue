<script setup lang="ts">
import type { ProcessEnergyItem, ProcessEnergySnapshot } from '@/bindings'
import { commands } from '@/bindings'
import { Activity, Info, RefreshCw } from 'lucide-vue-next'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()

const snapshot = ref<ProcessEnergySnapshot | null>(null)
const isLoading = ref(false)
const error = ref<string | null>(null)
let refreshTimer: ReturnType<typeof setInterval> | undefined

const items = computed(() => snapshot.value?.items ?? [])
const visibleItems = computed(() => items.value.slice(0, 5))
const maxImpact = computed(() => Math.max(...items.value.map(item => item.energyImpact), 1))

onMounted(() => {
  refreshConsumers()
  refreshTimer = setInterval(refreshConsumers, 30_000)
})

onUnmounted(() => {
  if (refreshTimer)
    clearInterval(refreshTimer)
})

async function refreshConsumers() {
  isLoading.value = true
  error.value = null

  try {
    snapshot.value = await commands.getTopEnergyConsumers()
    error.value = snapshot.value.unavailableReason
  }
  catch (err) {
    error.value = err instanceof Error ? err.message : t('flow.unable_read_process_energy')
    snapshot.value = null
  }
  finally {
    isLoading.value = false
  }
}

function impactLevel(item: ProcessEnergyItem) {
  if (item.energyImpact >= 30)
    return t('flow.level_high')
  if (item.energyImpact >= 10)
    return t('flow.level_medium')
  return t('flow.level_low')
}

function impactWidth(item: ProcessEnergyItem) {
  return `${Math.max(4, Math.min(100, (item.energyImpact / maxImpact.value) * 100))}%`
}

function formatImpact(value: number) {
  return Math.round(value).toString()
}
</script>

<template>
  <section class="top-consumers-section flex min-h-[300px] flex-col rounded-2xl border bg-background/80 p-4 shadow-sm">
    <div class="mb-4 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <Activity class="size-4 text-amber-500" />
        <h2 class="text-sm font-semibold">
          {{ $t('flow.top_energy_consumers') }}
        </h2>
        <Info class="size-3.5 text-muted-foreground" />
      </div>

      <button
        class="inline-flex size-8 items-center justify-center rounded-lg border bg-background/80 text-muted-foreground shadow-sm transition-colors hover:text-foreground disabled:opacity-60"
        type="button"
        :disabled="isLoading"
        aria-label="Refresh top energy consumers"
        @click="refreshConsumers"
      >
        <RefreshCw class="size-3.5" :class="{ 'animate-spin': isLoading }" />
      </button>
    </div>

    <div v-if="visibleItems.length" class="top-consumers-list overflow-hidden rounded-xl border bg-muted/10">
      <div
        v-for="(item, index) in visibleItems"
        :key="`${item.pid}-${item.command}`"
        class="consumer-row grid min-h-[44px] items-center gap-3 border-b px-4 py-2 last:border-b-0"
      >
        <div class="min-w-0">
          <div class="flex items-center gap-2">
            <span class="w-5 shrink-0 text-xs font-semibold text-muted-foreground">
              {{ index + 1 }}
            </span>
            <span class="truncate text-sm font-semibold">
              {{ item.name }}
            </span>
          </div>
          <div class="mt-1 truncate pl-7 text-xs text-muted-foreground">
            CPU {{ item.cpuPercent.toFixed(1) }}% · MEM {{ item.memoryPercent.toFixed(1) }}% · {{ $t('flow.estimated') }}
          </div>
        </div>

        <div class="impact-bar h-2 rounded-full bg-muted">
          <div
            class="h-full rounded-full bg-amber-500/80"
            :style="{ width: impactWidth(item) }"
          />
        </div>

        <div class="text-right">
          <div class="font-mono text-sm font-semibold tabular-nums">
            {{ formatImpact(item.energyImpact) }}
          </div>
          <div class="text-[11px] text-muted-foreground">
            {{ impactLevel(item) }}
          </div>
        </div>
      </div>
    </div>

    <div v-else class="top-consumers-card rounded-xl border bg-muted/15 p-5">
      <div class="text-sm font-semibold">
        {{ isLoading ? $t('flow.reading_processes') : $t('flow.energy_data_unavailable') }}
      </div>
      <p class="mt-2 text-sm text-muted-foreground">
        {{ error || $t('flow.energy_data_unavailable_desc') }}
      </p>
    </div>

    <p class="mt-3 text-xs text-muted-foreground">
      {{ $t('flow.energy_impact_desc') }}
    </p>
  </section>
</template>

<style scoped>
.top-consumers-section {
  container-type: inline-size;
}

@container (max-width: 430px) {
  .top-consumers-section {
    padding: 14px;
  }

  .top-consumers-card {
    padding: 14px;
  }

  .consumer-row {
    grid-template-columns: 1fr;
  }
}

@container (min-width: 431px) {
  .consumer-row {
    grid-template-columns: minmax(0, 1fr) minmax(72px, 0.45fr) 52px;
  }
}
</style>
