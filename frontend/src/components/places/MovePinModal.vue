<!--
Set or move a place's pin. The pin stays in the middle and the map moves
under it (Uber's and Jobber's fix for a wrong pin at the door), so a finger
never covers the spot being chosen. "Use this spot" saves it; a pin set by
hand is exact from then on.

On a phone, "Use where I am" centres the map on the device once, for
someone standing at the door of the place. The position goes to the map and
nowhere else: it is sent only as the spot they then choose.

Only ever opened while the effective map is on.
-->
<script setup lang="ts">
import { ref, watch } from 'vue'
import { useMobileDetection } from '@/composables/useMobileDetection'
import { useWhereIAm } from '@/composables/useWhereIAm'
import { TEXT_ACTION } from './styles'
import type { LatLon, TileSource } from '@nosdesk/core/utils/mapTiles'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import LocationMap from '@/components/location/LocationMap.vue'

const props = defineProps<{
  show: boolean
  /** Whose pin: the place's name. */
  name: string
  tileSource: TileSource
  /** Where the pin starts: the pin it has, or the nearest thing known. */
  start: LatLon | null
  /** The opening zoom; close for a pin being corrected, wide for a first one. */
  zoom: number
  /** Offer to take the pin away (a location's own, which then reads as its site's). */
  removable?: boolean
  saving?: boolean
  error?: string | null
}>()

const emit = defineEmits<{ close: []; save: [point: LatLon]; remove: [] }>()

const point = ref<LatLon | null>(null)
const map = ref<InstanceType<typeof LocationMap> | null>(null)
const { isMobile: phone } = useMobileDetection('md')
const whereIAm = useWhereIAm(phone, (at) => map.value?.setView(at, 17))

watch(
  () => props.show,
  (open) => {
    if (open) point.value = props.start
    whereIAm.reset()
  },
  { immediate: true },
)
</script>

<template>
  <Modal :show="show" :title="$t('places-pin-title', { name })" size="lg" remove-padding @close="emit('close')">
    <div class="flex flex-col" data-testid="move-pin">
      <AlertMessage v-if="error" type="error" :message="error" class="m-4" />
      <div class="h-[min(60vh,28rem)] w-full">
        <LocationMap
          v-if="show"
          ref="map"
          center-pin
          :center="start"
          :zoom="zoom"
          :tile-source="tileSource"
          :cooperative="false"
          :fallback-foot="false"
          :label="$t('places-pin-title', { name })"
          @center="point = $event"
        />
      </div>
      <!-- What is true of a pin set by hand, and on a phone the way to
           start from where the person is standing. -->
      <div class="flex min-h-11 items-center justify-between gap-3 border-t border-default px-4 py-1">
        <p class="min-w-0 text-sm text-secondary" :role="whereIAm.failed.value ? 'status' : undefined">
          {{ whereIAm.failed.value ? $t('place-picker-locate-failed') : $t('place-picker-pin-exact') }}
        </p>
        <button
          v-if="whereIAm.available.value"
          type="button"
          class="min-h-11 shrink-0 text-base"
          :class="TEXT_ACTION"
          :disabled="whereIAm.locating.value"
          data-testid="move-pin-locate"
          @click="whereIAm.locate"
        >
          {{ $t('place-picker-use-where-i-am') }}
        </button>
      </div>
    </div>

    <template #footer>
      <div class="modal-actions">
        <Button v-if="removable" variant="ghost" :disabled="saving" @click="emit('remove')">{{ $t('places-pin-remove') }}</Button>
        <Button variant="ghost" @click="emit('close')">{{ $t('common-cancel') }}</Button>
        <Button :loading="saving" :disabled="!point" data-testid="move-pin-save" @click="point && emit('save', point)">
          {{ $t('places-pin-use') }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
