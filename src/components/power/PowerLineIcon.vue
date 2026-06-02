<script setup lang="ts">
withDefaults(defineProps<{
  kind: 'battery' | 'screen' | 'soc' | 'system'
}>(), {
  kind: 'system',
})
</script>

<template>
  <svg
    class="power-line-icon"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="2.25"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <g v-if="kind === 'screen'">
      <rect x="3" y="4.5" width="18" height="12.5" rx="2.6" />
      <path d="M9.5 20h5" />
      <path d="M12 17v3" />
      <path d="M7.2 8.2h9.6" class="power-line-soft" />
    </g>

    <g v-else-if="kind === 'soc'">
      <rect x="5.7" y="5.7" width="12.6" height="12.6" rx="2.4" />
      <rect x="8.5" y="8.5" width="7" height="7" rx="1.4" />
      <path d="M8.2 2.7v3M12 2.7v3M15.8 2.7v3" />
      <path d="M8.2 18.3v3M12 18.3v3M15.8 18.3v3" />
      <path d="M2.7 8.2h3M2.7 12h3M2.7 15.8h3" />
      <path d="M18.3 8.2h3M18.3 12h3M18.3 15.8h3" />
    </g>

    <g v-else-if="kind === 'battery'">
      <rect x="2.4" y="4.4" width="17.8" height="15.2" rx="3.6" />
      <path d="M21.6 9v6" />
      <rect class="power-line-battery-fill" x="6" y="8.1" width="10.6" height="7.8" rx="2" />
    </g>

    <g v-else>
      <path d="M12 3.2 19.5 7.5v8.9L12 20.8l-7.5-4.4V7.5L12 3.2z" />
      <path d="M12 8.2 15.4 10.1v3.8L12 15.8l-3.4-1.9v-3.8L12 8.2z" />
      <path d="M12 3.2v5" class="power-line-soft" />
      <path d="M4.5 7.5 8.6 10" class="power-line-soft" />
      <path d="M19.5 7.5 15.4 10" class="power-line-soft" />
    </g>
  </svg>
</template>

<style scoped>
.power-line-icon {
  display: block;
}

.power-line-soft {
  opacity: 0.55;
}

.power-line-battery-fill {
  fill: currentColor;
  stroke: none;
  opacity: 0.92;
}
</style>
