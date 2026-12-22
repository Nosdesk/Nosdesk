<!--
Your team: invite the people who answer requests. Each invite is a real one,
through the same call as People > Add, as staff; roles and groups are
changed later on People.
-->
<script setup lang="ts">
import { ref } from 'vue'
import { useFluent } from 'fluent-vue'
import userService from '@/services/userService'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import { extractErrorMessage } from '@/utils/errors'

const fluent = useFluent()
const name = ref('')
const email = ref('')
const sending = ref(false)
const error = ref('')
const invited = ref<{ name: string; email: string }[]>([])

async function invite() {
  if (!name.value.trim() || !email.value.trim()) return
  sending.value = true
  error.value = ''
  try {
    await userService.createUser({ name: name.value, email: email.value, role: 'agent', send_invitation: true })
    invited.value.push({ name: name.value.trim(), email: email.value.trim().toLowerCase() })
    name.value = ''
    email.value = ''
  } catch (e) {
    error.value = extractErrorMessage(e, fluent.$t('setup-flow-team-failed'))
  } finally {
    sending.value = false
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <ul v-if="invited.length > 0" class="flex flex-col gap-2" role="status">
      <li v-for="p in invited" :key="p.email" class="flex items-center gap-2 text-sm text-primary">
        <Icon name="check" size="sm" class="text-status-success" aria-hidden="true" />
        {{ $t('setup-flow-team-invited', { name: p.name, email: p.email }) }}
      </li>
    </ul>
    <form class="flex flex-col gap-3" @submit.prevent="invite">
      <FormInput v-model="name" :label="$t('setup-flow-team-name')" autocomplete="off" />
      <FormInput v-model="email" type="email" :label="$t('setup-flow-team-email')" autocomplete="off" :error="error || undefined" />
      <Button type="submit" variant="secondary" :loading="sending" :disabled="!name.trim() || !email.trim()" class="self-start">
        {{ $t('setup-flow-team-invite') }}
      </Button>
    </form>
    <p class="text-xs text-tertiary">{{ $t('setup-flow-team-note') }}</p>
  </div>
</template>
