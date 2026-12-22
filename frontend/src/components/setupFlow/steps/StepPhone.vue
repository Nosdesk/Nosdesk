<!--
Nosdesk on your phone: a QR code for each store and this server's address
to type into the app (release decision 9: no sign-in in the code). Signing
in on the phone is what makes the phone count, so nothing is ticked here.
-->
<script setup lang="ts">
import { onMounted, ref } from 'vue'
import QRCode from 'qrcode'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import AssetImg from '@/components/common/AssetImg.vue'
import type { IconName } from '@/components/common/icons'

/** The same links the app's server check opens (mobile/src/serverConfig.ts). */
const STORES: { id: string; icon: IconName; labelKey: string; url: string }[] = [
  { id: 'ios', icon: 'apple', labelKey: 'setup-flow-phone-app-store', url: 'https://apps.apple.com/app/id6806547339' },
  { id: 'android', icon: 'android', labelKey: 'setup-flow-phone-play-store', url: 'https://play.google.com/store/apps/details?id=com.nosdesk.app' },
]

const codes = ref<Record<string, string>>({})
const server = window.location.origin
const copied = ref(false)

onMounted(async () => {
  for (const s of STORES) {
    try {
      codes.value[s.id] = await QRCode.toDataURL(s.url, { width: 144, margin: 1, color: { dark: '#000000', light: '#ffffff' } })
    } catch {
      // The store link below still works without its code.
    }
  }
})

async function copyServer() {
  try {
    await navigator.clipboard.writeText(server)
    copied.value = true
    setTimeout(() => (copied.value = false), 2000)
  } catch {
    copied.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <div class="grid grid-cols-2 gap-3">
      <a
        v-for="s in STORES"
        :key="s.id"
        :href="s.url"
        target="_blank"
        rel="noopener noreferrer"
        class="flex flex-col items-center gap-2 rounded-lg border border-default p-3 text-sm text-primary hover:bg-surface-hover focus-visible:outline-2 focus-visible:outline-accent"
      >
        <AssetImg v-if="codes[s.id]" :src="codes[s.id]" :alt="$t('setup-flow-phone-qr-alt', { store: $t(s.labelKey) })" class="hidden h-28 w-28 rounded sm:block" />
        <span class="flex items-center gap-1.5 font-medium">
          <Icon :name="s.icon" size="sm" aria-hidden="true" />
          {{ $t(s.labelKey) }}
        </span>
      </a>
    </div>
    <div class="flex flex-col gap-1.5">
      <span class="text-sm font-medium text-primary">{{ $t('setup-flow-phone-server') }}</span>
      <div class="flex items-center gap-2">
        <code class="min-w-0 flex-1 truncate rounded-md bg-surface-alt px-3 py-2 text-sm text-primary">{{ server }}</code>
        <Button type="button" variant="secondary" size="sm" @click="copyServer">
          {{ copied ? $t('setup-flow-copied') : $t('setup-flow-copy') }}
        </Button>
      </div>
      <p class="text-xs text-tertiary">{{ $t('setup-flow-phone-server-note') }}</p>
    </div>
  </div>
</template>
