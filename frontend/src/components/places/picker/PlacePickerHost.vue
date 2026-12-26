<!--
Where the place picker opens: a 420 px popover beside what opened it on
desktop, a page pushed over the screen on a phone (02-experience.md 6.3,
decision E14: pushed pages everywhere but Places itself).

The picker is mounted only while open, so each opening starts on the list
with nothing typed.
-->
<script setup lang="ts">
import { computed, toRef } from 'vue'
import { DialogContent, DialogPortal, DialogRoot, DialogTitle, VisuallyHidden } from 'reka-ui'
import Popover from '@/components/common/Popover.vue'
import { useResponsiveSheet } from '@/composables/useResponsiveSheet'
import PlacePicker from './PlacePicker.vue'
import type { SiteRow } from '@nosdesk/core/types/places'
import type { PickerAccepts, PlaceChoice, SiteChoice } from './pickerModel'

const props = withDefaults(defineProps<{
  open: boolean
  /** What the popover hangs from on desktop. */
  anchor: HTMLElement | null
  accepts?: PickerAccepts
  requester?: { uuid: string; name: string } | null
  client?: { id?: number; name: string; siteIds: number[]; leads?: boolean } | null
  nearSiteId?: number | null
  current?: { latitude: number | null; longitude: number | null } | null
  backLabel?: string
  nameable?: Exclude<PlaceChoice, SiteChoice> | null
  startAt?: 'list' | 'pin'
  home?: boolean | null
  siteFits?: ((site: SiteRow) => boolean) | null
  /** Where the popover sits against its anchor. */
  placement?: 'bottom-start' | 'bottom-end'
  /** Render as the phone page whatever the width (the verify harness). */
  forcePhone?: boolean
}>(), {
  // Absent must stay "not asked", where Vue would read a boolean as false.
  home: null,
})

const emit = defineEmits<{ close: []; choose: [choice: PlaceChoice]; mark: [home: boolean] }>()

const { isMobile } = useResponsiveSheet({ open: toRef(props, 'open'), onDismiss: () => emit('close') })
const phone = computed(() => props.forcePhone || isMobile.value)

const picker = computed(() => ({
  accepts: props.accepts,
  requester: props.requester,
  client: props.client,
  nearSiteId: props.nearSiteId,
  current: props.current,
  backLabel: props.backLabel,
  nameable: props.nameable,
  siteFits: props.siteFits ?? null,
  startAt: props.startAt,
  home: props.home,
}))

function onOpenChange(open: boolean): void {
  if (!open) emit('close')
}
</script>

<template>
  <DialogRoot v-if="phone" :open="open" @update:open="onOpenChange">
    <DialogPortal>
      <DialogContent as-child :aria-describedby="undefined">
        <div class="place-picker-page fixed inset-0 z-overlay flex flex-col bg-surface outline-none" aria-modal="true" data-testid="place-picker-page">
          <VisuallyHidden as-child>
            <DialogTitle>{{ $t('place-picker-aria') }}</DialogTitle>
          </VisuallyHidden>
          <PlacePicker v-bind="picker" phone @choose="emit('choose', $event)" @mark="emit('mark', $event)" @close="emit('close')" />
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>

  <Popover
    v-else-if="anchor"
    :open="open"
    :anchor="{ type: 'element', element: () => anchor }"
    :placement="placement ?? 'bottom-end'"
    :aria-label="$t('place-picker-aria')"
    popover-class="flex max-h-[min(34rem,80vh)] w-[420px] max-w-[calc(100vw-1rem)] flex-col overflow-hidden rounded-xl border border-default bg-surface"
    @close="emit('close')"
  >
    <PlacePicker v-if="open" v-bind="picker" @choose="emit('choose', $event)" @mark="emit('mark', $event)" @close="emit('close')" />
  </Popover>
</template>

<style>
/* Global: portalled out of the scoped-style context. The page comes in from
   the trailing edge, as a pushed page does. */
.place-picker-page[data-state='open'] {
  animation: place-picker-push 280ms cubic-bezier(0.32, 0.72, 0, 1);
}
.place-picker-page[data-state='closed'] {
  animation: place-picker-pop 220ms cubic-bezier(0.32, 0.72, 0, 1);
}
@keyframes place-picker-push {
  from { transform: translateX(100%); }
  to { transform: none; }
}
@keyframes place-picker-pop {
  from { transform: none; }
  to { transform: translateX(100%); }
}
@media (prefers-reduced-motion: reduce) {
  .place-picker-page[data-state] {
    animation-duration: 1ms;
  }
}
</style>
