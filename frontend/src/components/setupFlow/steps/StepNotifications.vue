<!--
Hear about new requests: this browser's notifications. The bell and email
reach the person whatever they choose here; this is what interrupts them.
What interrupts, and for which kinds of event, stays in Settings >
Notifications.
-->
<script setup lang="ts">
import { ref } from 'vue'
import { requestNotificationPermission } from '@/composables/useNotificationSSE'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'

const emit = defineEmits<{ changed: [] }>()

const permission = ref<NotificationPermission | 'unsupported'>(
  'Notification' in window ? Notification.permission : 'unsupported',
)
const asking = ref(false)

async function allow() {
  asking.value = true
  try {
    await requestNotificationPermission()
  } finally {
    asking.value = false
    permission.value = 'Notification' in window ? Notification.permission : 'unsupported'
    emit('changed')
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <p v-if="permission === 'granted'" class="flex items-center gap-2 text-sm text-status-success" role="status">
      <Icon name="check" size="sm" aria-hidden="true" />
      {{ $t('setup-flow-notifications-on') }}
    </p>
    <p v-else-if="permission === 'denied'" class="text-sm text-secondary" role="status">
      {{ $t('setup-flow-notifications-blocked') }}
    </p>
    <Button v-else type="button" :loading="asking" @click="allow">
      {{ $t('setup-flow-notifications-allow') }}
    </Button>
    <p class="text-xs text-tertiary">{{ $t('setup-flow-notifications-anyway') }}</p>
  </div>
</template>
