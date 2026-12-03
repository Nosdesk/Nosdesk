<!--
Choose a client: "No client" first, then the workspace's live clients by
name, each found by its name or code. A client archived since it was
chosen still names itself, so the field never reads as empty while it
holds one, but it can't be chosen again: the server takes live clients
only.
-->
<script setup lang="ts">
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import SearchableDropdown from '@/components/common/SearchableDropdown.vue'
import type { DropdownOption } from '@/components/common/dropdownOption'
import { useClients } from '@/composables/useClients'

defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    modelValue: number | null
    label?: string
    description?: string
    size?: 'xs' | 'sm' | 'md' | 'lg'
    disabled?: boolean
    /** The words for no client, where "No client" reads wrong ("Our
     *  places" for a site). */
    noneLabel?: string
  }>(),
  { label: undefined, description: undefined, size: 'sm', disabled: false, noneLabel: undefined },
)

const emit = defineEmits<{ 'update:modelValue': [id: number | null] }>()

const { $t } = useFluent()
const { live, byId } = useClients()

const NONE = 'none'

const options = computed<DropdownOption[]>(() => {
  const out: DropdownOption[] = [{ value: NONE, label: props.noneLabel ?? $t('clients-picker-none') }]
  for (const client of live.value) {
    out.push({ value: String(client.id), label: client.name, description: client.code ?? undefined })
  }
  const held = props.modelValue == null ? null : byId.value.get(props.modelValue)
  if (held?.archived_at) {
    out.push({ value: String(held.id), label: $t('clients-picker-archived', { name: held.name }), disabled: true })
  }
  return out
})

const value = computed(() => (props.modelValue == null ? NONE : String(props.modelValue)))

function onPick(next: string): void {
  const id = next === NONE ? null : Number(next)
  if (id !== props.modelValue) emit('update:modelValue', id)
}
</script>

<template>
  <SearchableDropdown
    v-bind="$attrs"
    :model-value="value"
    :options="options"
    :label="label"
    :description="description"
    :size="size"
    :disabled="disabled"
    :search-placeholder="$t('clients-picker-find')"
    :empty-message="$t('clients-picker-no-match')"
    data-testid="client-picker"
    @update:model-value="onPick"
  />
</template>
