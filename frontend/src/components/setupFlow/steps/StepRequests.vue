<!--
Where requests arrive: the workspace's addresses as Setup reads them, with
the first act the onboarding research settled on, sending yourself a ticket
(09-synthesis). The request form and writing a ticket in place are named so
the person knows they exist; both are changed from Setup.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import type { SetupState } from '@nosdesk/core/services/setupService'
import Button from '@/components/common/Button.vue'
import LinkButton from '@/components/common/LinkButton.vue'
import Icon from '@/components/common/Icon.vue'

const props = defineProps<{ setup: SetupState | null }>()

const addresses = computed(() =>
  (props.setup?.email.addresses ?? []).filter((a) => a.enabled && a.address).map((a) => a.address as string),
)
const formOn = computed(() => props.setup?.request_form.enabled ?? false)
const copied = ref<string | null>(null)

async function copy(address: string) {
  try {
    await navigator.clipboard.writeText(address)
    copied.value = address
    setTimeout(() => (copied.value = null), 2000)
  } catch {
    copied.value = null
  }
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <div v-if="addresses.length > 0" class="flex flex-col gap-2">
      <span class="text-sm font-medium text-primary">{{ $t('setup-flow-requests-address') }}</span>
      <div v-for="a in addresses" :key="a" class="flex items-center gap-2">
        <code class="min-w-0 flex-1 truncate rounded-md bg-surface-alt px-3 py-2 text-sm text-primary">{{ a }}</code>
        <Button type="button" variant="secondary" size="sm" @click="copy(a)">
          {{ copied === a ? $t('setup-flow-copied') : $t('setup-flow-copy') }}
        </Button>
      </div>
      <LinkButton :href="`mailto:${addresses[0]}`" icon="email" class="mt-1 self-start">
        {{ $t('setup-flow-requests-send-yourself') }}
      </LinkButton>
      <p class="text-xs text-tertiary">{{ $t('setup-flow-requests-send-yourself-note') }}</p>
    </div>
    <p v-else class="rounded-md bg-surface-alt px-3 py-2 text-sm text-secondary">
      {{ $t('setup-flow-requests-no-address') }}
    </p>

    <ul class="flex flex-col gap-3 text-sm">
      <li class="flex items-start gap-3">
        <Icon name="link" size="sm" class="mt-0.5 shrink-0 text-tertiary" aria-hidden="true" />
        <span class="text-secondary">{{ formOn ? $t('setup-flow-requests-form-on') : $t('setup-flow-requests-form-off') }}</span>
      </li>
      <li class="flex items-start gap-3">
        <Icon name="ticket" size="sm" class="mt-0.5 shrink-0 text-tertiary" aria-hidden="true" />
        <span class="text-secondary">{{ $t('setup-flow-requests-write') }}</span>
      </li>
    </ul>
  </div>
</template>
