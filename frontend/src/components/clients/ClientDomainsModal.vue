<!--
A client's mail domains, and who each would bring in, before anything is
saved.

A domain tags people: someone whose address is at it joins the client,
but only once the workspace trusts that address (they signed in with it,
answered a link sent to it, or the sign-in provider or directory vouches
for it), so a stranger sending mail From the domain inherits nothing. The
preview says, per domain, who joins now, who waits for their address to
be trusted, and who stays in the client they're already in; and how many
people a removed domain had brought in, who leave.

Every change is previewed against the server (`preview: true` writes
nothing), so the counts and the refusals (a personal email provider, one
of the workspace's own domains, another client's) are the server's.
-->
<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { clientsKeys, clientsService } from '@nosdesk/core/services/clientsService'
import type { DomainChange } from '@nosdesk/core/types/clients'
import { useToastStore } from '@nosdesk/core/stores/toast'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import IconButton from '@/components/common/IconButton.vue'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { extractErrorMessage } from '@/utils/errors'
import { cleanDomain } from './clientsModel'

const props = defineProps<{
  show: boolean
  clientId: number
  clientName: string
  /** The domains it has now. */
  domains: string[]
  /** An archived client's domains bring no one in. */
  archived?: boolean
}>()

const emit = defineEmits<{ close: []; saved: [] }>()

const { $t } = useFluent()
const toast = useToastStore()
const queryCache = useWorkspaceQueryCache()

const list = ref<string[]>([])
const draft = ref('')
const draftError = ref<string | null>(null)
const preview = ref<DomainChange | null>(null)
const previewError = ref<string | null>(null)
const checking = ref(false)
const saving = ref(false)

watch(
  () => props.show,
  (open) => {
    if (!open) return
    list.value = [...props.domains]
    draft.value = ''
    draftError.value = null
    preview.value = null
    previewError.value = null
  },
  { immediate: true },
)

const changed = computed(() => {
  const before = [...props.domains].sort().join(',')
  return [...list.value].sort().join(',') !== before
})

function add(): void {
  const raw = draft.value
  if (!raw.trim()) return
  // Several at once: "acme.com, acme.com.au".
  const parts = raw.split(/[\s,;]+/).filter(Boolean)
  const next = [...list.value]
  for (const part of parts) {
    const domain = cleanDomain(part)
    if (!domain) {
      draftError.value = $t('clients-domains-not-a-domain', { domain: part.trim() })
      return
    }
    if (!next.includes(domain)) next.push(domain)
  }
  list.value = next
  draft.value = ''
  draftError.value = null
}

function remove(domain: string): void {
  list.value = list.value.filter((d) => d !== domain)
}

// Each change asks the server what it would do, a moment after the last.
let timer: ReturnType<typeof setTimeout> | null = null
let asked = 0
watch(
  [list, () => props.show],
  () => {
    if (timer) clearTimeout(timer)
    if (!props.show || !changed.value) {
      preview.value = null
      previewError.value = null
      checking.value = false
      return
    }
    checking.value = true
    timer = setTimeout(async () => {
      const ask = ++asked
      try {
        const answer = await clientsService.replaceDomains(props.clientId, list.value, true)
        if (ask !== asked) return
        preview.value = answer
        previewError.value = null
      } catch (e) {
        if (ask !== asked) return
        preview.value = null
        previewError.value = extractErrorMessage(e, $t('clients-domains-check-failed'))
      } finally {
        if (ask === asked) checking.value = false
      }
    }, 300)
  },
  { deep: true },
)
onBeforeUnmount(() => {
  if (timer) clearTimeout(timer)
})

/** What the change does to each domain, in words. */
const lines = computed(() => {
  const answer = preview.value
  if (!answer) return []
  return answer.domains
    .filter((d) => d.added)
    .map((d) => {
      const parts: string[] = []
      if (d.joining) parts.push($t('clients-domains-joining', { count: d.joining, client: props.clientName }))
      if (d.waiting) parts.push($t('clients-domains-waiting', { count: d.waiting }))
      if (d.elsewhere) parts.push($t('clients-domains-elsewhere', { count: d.elsewhere }))
      return { domain: d.domain, text: parts.length ? parts.join(' · ') : $t('clients-domains-nobody-yet') }
    })
})
const leaving = computed(() => preview.value?.leaving ?? 0)
const removed = computed(() => preview.value?.removed ?? [])

async function save(): Promise<void> {
  if (saving.value) return
  saving.value = true
  try {
    const done = await clientsService.replaceDomains(props.clientId, list.value, false)
    const joined = done.domains.reduce((n, d) => n + d.joining, 0)
    if (joined || done.leaving) {
      toast.success(
        [
          joined ? $t('clients-domains-joined', { count: joined, client: props.clientName }) : null,
          done.leaving ? $t('clients-domains-left', { count: done.leaving, client: props.clientName }) : null,
        ]
          .filter(Boolean)
          .join(' '),
      )
    }
    await Promise.all([
      queryCache.invalidateQueries({ key: clientsKeys.domains(props.clientId) }),
      queryCache.invalidateQueries({ key: clientsKeys.brief(props.clientId) }),
    ])
    emit('saved')
    emit('close')
  } catch (e) {
    previewError.value = extractErrorMessage(e, $t('clients-save-failed'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <Modal :show="show" :title="$t('clients-domains-title', { client: clientName })" size="md" @close="emit('close')">
    <div class="flex flex-col gap-4" data-testid="client-domains">
      <p class="text-sm text-secondary">{{ $t('clients-domains-explain', { client: clientName }) }}</p>
      <p v-if="archived" class="text-sm text-secondary">{{ $t('clients-domains-archived', { client: clientName }) }}</p>

      <form class="flex items-start gap-2" @submit.prevent="add">
        <FormInput
          v-model="draft"
          class="min-w-0 flex-1"
          :aria-label="$t('clients-domains-add-label')"
          :placeholder="$t('clients-domains-add-placeholder')"
          :error="draftError ?? undefined"
          autocomplete="off"
          autocapitalize="none"
          spellcheck="false"
          data-testid="client-domains-input"
          @input="draftError = null"
        />
        <Button type="submit" variant="secondary" :disabled="!draft.trim()">{{ $t('clients-domains-add') }}</Button>
      </form>

      <ul v-if="list.length" class="flex flex-col divide-y divide-default rounded-lg border border-default" data-testid="client-domains-list">
        <li v-for="domain in list" :key="domain" class="flex min-h-11 items-center gap-3 py-1 pl-3 pr-1">
          <div class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-sm font-medium text-primary">{{ domain }}</span>
            <span v-if="lines.find((l) => l.domain === domain)" class="text-xs text-secondary max-md:text-sm">
              {{ lines.find((l) => l.domain === domain)!.text }}
            </span>
          </div>
          <IconButton icon="close" size="sm" variant="ghost" :label="$t('clients-domains-remove', { domain })" :tooltip="false" @click="remove(domain)" />
        </li>
      </ul>
      <p v-else class="text-sm text-secondary">{{ $t('clients-domains-none') }}</p>

      <p v-if="removed.length && leaving" class="text-sm text-primary" data-testid="client-domains-leaving">
        {{ $t('clients-domains-leaving', { count: leaving, client: clientName, domains: removed.join(', ') }) }}
      </p>
      <p v-else-if="removed.length" class="text-sm text-secondary">
        {{ $t('clients-domains-removed-nobody', { domains: removed.join(', ') }) }}
      </p>
      <AlertMessage v-if="previewError" type="error" :message="previewError" />
    </div>

    <template #footer>
      <div class="modal-actions">
        <Button variant="ghost" @click="emit('close')">{{ $t('common-cancel') }}</Button>
        <Button
          :loading="saving"
          :disabled="!changed || checking || !!previewError"
          data-testid="client-domains-save"
          @click="save"
        >{{ $t('common-save') }}</Button>
      </div>
    </template>
  </Modal>
</template>
