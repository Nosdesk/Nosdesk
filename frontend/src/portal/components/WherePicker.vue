<script setup lang="ts">
/**
 * The Where field on a new request (location 1.2): the places the requester's
 * client opens to them, by name path, the one they chose last first. Text
 * only, never a map, so the requester's browser asks no tile host for
 * anything. "None of these" leaves the place unset; staff place the job then.
 *
 * With one place the field starts folded into a line, "At Head office", with
 * Change to open it. With many, a filter narrows the list. The parent shows
 * the field only when there is at least one place.
 */
import { computed, ref, watch } from 'vue'
import { RadioGroupItem, RadioGroupRoot } from 'reka-ui'
import { useFluent } from 'fluent-vue'

import SearchInput from '@/components/common/SearchInput.vue'

import type { PortalPlaceChoice } from '../service'

const props = defineProps<{ places: PortalPlaceChoice[]; disabled?: boolean }>()
const model = defineModel<PortalPlaceChoice | null>({ required: true })
const { $t: t } = useFluent()

const NONE = 'none'
/** A filter appears past this many places. */
const FILTER_FROM = 7
const SEPARATOR = ' › '

const keyOf = (p: PortalPlaceChoice): string => `${p.site_id}:${p.location_id ?? ''}`

const open = ref(props.places.length > 1)
watch(
  () => props.places.length,
  (n) => {
    if (n > 1) open.value = true
  },
)

const query = ref('')
const shown = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return props.places
  return props.places.filter((p) => p.label.toLowerCase().includes(q))
})

/** The name path as the place's own name and the places it sits in. */
function parts(label: string): { within: string; name: string } {
  const at = label.lastIndexOf(SEPARATOR)
  if (at < 0) return { within: '', name: label }
  return { within: label.slice(0, at + SEPARATOR.length), name: label.slice(at + SEPARATOR.length) }
}

const selected = computed(() => (model.value ? keyOf(model.value) : NONE))

function choose(key: unknown): void {
  if (key === NONE) {
    model.value = null
    return
  }
  model.value = props.places.find((p) => keyOf(p) === key) ?? null
}

const rowClass =
  'flex items-center gap-3 min-h-11 text-left rounded-lg border border-default px-3 py-2 hover:bg-surface-hover aria-checked:border-accent aria-checked:bg-accent/5 focus:outline-none focus-visible:ring-2 focus-visible:ring-accent'
</script>

<template>
  <fieldset class="flex flex-col gap-2" :disabled="disabled">
    <legend class="text-xs font-medium text-tertiary uppercase tracking-wide mb-2">{{ t('portal-where-label') }}</legend>

    <div v-if="!open" class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
      <span class="text-primary">
        {{ model ? t('portal-where-at', { place: model.label }) : t('portal-where-none') }}
      </span>
      <button
        type="button"
        class="text-accent font-medium hover:underline rounded focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        :disabled="disabled"
        @click="open = true"
      >
        {{ t('portal-where-change') }}
      </button>
    </div>

    <template v-else>
      <SearchInput v-if="places.length >= FILTER_FROM" v-model="query" :placeholder="t('portal-where-find')" />
      <RadioGroupRoot
        :model-value="selected"
        class="flex flex-col gap-2"
        :class="places.length >= FILTER_FROM ? 'max-h-80 overflow-y-auto p-0.5 -m-0.5' : ''"
        @update:model-value="choose"
      >
        <RadioGroupItem
          v-for="place in shown"
          :key="keyOf(place)"
          :value="keyOf(place)"
          :class="rowClass"
        >
          <span class="w-3.5 h-3.5 shrink-0 rounded-full border border-default flex items-center justify-center" aria-hidden="true">
            <span v-if="selected === keyOf(place)" class="w-2 h-2 rounded-full bg-accent" />
          </span>
          <span class="min-w-0 text-sm break-words">
            <span class="text-secondary">{{ parts(place.label).within }}</span>
            <span class="font-medium text-primary">{{ parts(place.label).name }}</span>
          </span>
        </RadioGroupItem>
        <p v-if="!shown.length" class="text-sm text-secondary px-1">{{ t('portal-where-no-match') }}</p>
        <RadioGroupItem :value="NONE" :class="rowClass">
          <span class="w-3.5 h-3.5 shrink-0 rounded-full border border-default flex items-center justify-center" aria-hidden="true">
            <span v-if="selected === NONE" class="w-2 h-2 rounded-full bg-accent" />
          </span>
          <span class="text-sm font-medium text-primary">{{ t('portal-where-none') }}</span>
        </RadioGroupItem>
      </RadioGroupRoot>
    </template>
  </fieldset>
</template>
