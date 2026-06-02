import type { NormalizedResource } from '@/bindings'

export type PowerMode = 'battery' | 'charging' | 'charged'

export function resolvePowerMode(power: Pick<NormalizedResource, 'externalConnected' | 'isCharging'>): PowerMode {
  if (power.externalConnected === false)
    return 'battery'

  if (power.externalConnected === true && power.isCharging)
    return 'charging'

  if (power.externalConnected === true && !power.isCharging)
    return 'charged'

  return power.isCharging ? 'charging' : 'battery'
}

export function usePowerMode() {
  const power = usePower()

  return computed(() => resolvePowerMode(power.value))
}
