<script setup lang="ts">
type TrustState = 'measured' | 'derived' | 'estimated' | 'unavailable'

const props = defineProps<{
  state: TrustState
}>()

const badgeClass = computed(() => {
  switch (props.state) {
    case 'measured':
      return 'border-blue-500/20 bg-blue-500/10 text-blue-700 dark:text-blue-300'
    case 'derived':
      return 'border-amber-500/25 bg-amber-500/10 text-amber-700 dark:text-amber-300'
    case 'estimated':
      return 'border-violet-500/25 bg-violet-500/10 text-violet-700 dark:text-violet-300'
    case 'unavailable':
      return 'border-muted-foreground/15 bg-muted/50 text-muted-foreground'
  }
})
</script>

<template>
  <span
    class="inline-flex items-center rounded-full border px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide"
    :class="badgeClass"
  >
    {{ state }}
  </span>
</template>
