<script setup lang="ts">
const power = usePower()
</script>

<template>
  <div class="dashboard-shell flex min-w-0 flex-col">
    <EnergyStatusPanel v-if="!power.isRemote" />

    <div v-if="!power.isRemote" class="dashboard-row dashboard-row-primary">
      <PowerFlowDiagram />
      <BatteryHealthPanel />
    </div>

    <div v-if="!power.isRemote" class="dashboard-row dashboard-row-secondary">
      <PowerComponentsPanel />
      <PowerHistoryPanel />
    </div>

    <div v-else class="flex gap-6">
      <PowerStatus />
      <PowerFlow />
    </div>
  </div>
</template>

<style scoped>
.dashboard-shell {
  container-type: inline-size;
  gap: 16px;
  padding: 8px 16px 16px;
}

.dashboard-row {
  display: grid;
  min-width: 0;
  gap: 16px;
}

.dashboard-row-primary {
  grid-template-columns: minmax(0, 1.1fr) minmax(320px, 0.9fr);
}

.dashboard-row-secondary {
  align-items: stretch;
  grid-template-columns: minmax(360px, 0.9fr) minmax(520px, 1.35fr);
}

@container (max-width: 1500px) {
  .dashboard-shell {
    gap: 14px;
    padding: 8px 14px 14px;
  }

  .dashboard-row {
    gap: 14px;
  }

  .dashboard-row-primary {
    grid-template-columns: 1fr;
  }

  .dashboard-row-secondary {
    grid-template-columns: minmax(0, 0.95fr) minmax(0, 1.05fr);
  }
}

@container (max-width: 900px) {
  .dashboard-shell {
    gap: 12px;
    padding: 8px 12px 12px;
  }

  .dashboard-row {
    gap: 12px;
  }

  .dashboard-row-secondary {
    grid-template-columns: 1fr;
  }
}
</style>
