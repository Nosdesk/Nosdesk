<!--
A place in a form: the Move dialog's "To", the transition dialog's "Where is
it going?". It shows what is chosen as its path and opens the place picker,
as a popover on desktop and a pushed page on a phone, so the dialog itself
never scrolls sideways or nests a list.

Holds a site, or a location inside one: what an asset can be at.
-->
<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useResponsiveSheet } from '@/composables/useResponsiveSheet'
import Icon from '@/components/common/Icon.vue'
import PlacePath from '../PlacePath.vue'
import PlacePickerHost from './PlacePickerHost.vue'
import type { SiteRow } from '@nosdesk/core/types/places'
import type { PlaceChoice, SiteChoice } from './pickerModel'

withDefaults(
  defineProps<{
    label: string
    /** What the empty field says ("Choose a place"). */
    placeholder: string
    /** The site the form is about: it leads the picker's list. */
    nearSiteId?: number | null
    /** The page behind, for the phone's back control. */
    backLabel?: string
    disabled?: boolean
    /** Offer to empty the field again. */
    clearable?: boolean
    clearLabel?: string
    /** Whose sites lead the picker: a person's client, where they work. */
    client?: { id?: number; name: string; siteIds: number[] } | null
    /** The label is for screen readers only: a card's title already says it. */
    hideLabel?: boolean
    /** Only sites this keeps are offered. */
    siteFits?: ((site: SiteRow) => boolean) | null
  }>(),
  { nearSiteId: null, backLabel: '', disabled: false, clearable: false, clearLabel: '', client: null, hideLabel: false, siteFits: null },
)

const model = defineModel<SiteChoice | null>({ required: true })

const id = useId()
const open = ref(false)
const trigger = ref<HTMLElement | null>(null)
const { isMobile } = useResponsiveSheet({ open, onDismiss: () => (open.value = false) })

const parts = computed(() => (model.value ? model.value.label.split(' › ').map((name) => ({ name })) : []))

function onChoose(choice: PlaceChoice): void {
  open.value = false
  // The picker names anything else first, so a site is all that arrives.
  if (choice.kind === 'site') model.value = choice
}
</script>

<template>
  <div class="flex flex-col gap-1.5" data-testid="place-field">
    <span :id="`${id}-label`" :class="hideLabel ? 'sr-only' : 'text-xs font-medium uppercase tracking-wide text-tertiary'">{{ label }}</span>
    <div class="flex items-center gap-2">
      <button
        ref="trigger"
        type="button"
        class="flex min-h-9 w-full min-w-0 items-center justify-between gap-2 rounded-lg border border-field bg-surface-alt px-3 py-1.5 text-left text-sm transition-colors hover:border-strong focus:outline-none focus-visible:border-accent focus-visible:ring-2 focus-visible:ring-accent disabled:cursor-not-allowed disabled:opacity-50 max-md:min-h-11 max-md:text-base"
        :disabled="disabled"
        aria-haspopup="dialog"
        :aria-expanded="open"
        :aria-labelledby="`${id}-label ${id}-value`"
        data-testid="place-field-trigger"
        @click="open = !open"
      >
        <span :id="`${id}-value`" class="min-w-0 flex-1 [overflow-wrap:anywhere]" :class="model ? 'text-primary' : 'text-tertiary'">
          <PlacePath v-if="model" :parts="parts" />
          <template v-else>{{ placeholder }}</template>
        </span>
        <Icon :name="isMobile ? 'chevronRight' : 'chevronDown'" size="xs" class="shrink-0 text-tertiary" />
      </button>
      <button
        v-if="clearable && model && !disabled"
        type="button"
        class="shrink-0 rounded p-1 text-tertiary transition-colors hover:bg-surface-hover hover:text-primary max-md:p-2.5"
        :aria-label="clearLabel"
        :title="clearLabel"
        data-testid="place-field-clear"
        @click="model = null"
      >
        <Icon name="close" size="sm" />
      </button>
    </div>

    <PlacePickerHost
      :open="open"
      :anchor="trigger"
      accepts="site"
      placement="bottom-start"
      :near-site-id="nearSiteId"
      :client="client"
      :site-fits="siteFits"
      :back-label="backLabel"
      @close="open = false"
      @choose="onChoose"
    />
  </div>
</template>
