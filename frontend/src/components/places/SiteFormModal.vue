<!--
Add a site, or edit one: its name, whose it is, its address, whether it
is someone's home, and how to get in.

The client line appears once the workspace has a client: before then
every site is the workspace's own and there is nothing to choose.

A home asks who lives there, and may be saved without saying: erasing that
person then finds it by name and not only by its address.

Every address field may stay empty: a van or a pop-up studio is a site with
no fixed address, and stays in the tree with no pin. The server places the
address on save where it can, and the page offers Move pin for whatever it
couldn't place exactly, so nothing here asks for coordinates.
-->
<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { placesService, type SiteBody, type SiteEdit } from '@nosdesk/core/services/placesService'
import type { Site } from '@nosdesk/core/types/places'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import ClientPicker from '@/components/clients/ClientPicker.vue'
import UserPicker from '@/components/ticketComponents/UserPicker.vue'
import { useClients } from '@/composables/useClients'
import { extractErrorMessage } from '@/utils/errors'

const props = defineProps<{
  show: boolean
  /** The site to edit; absent to add one. */
  site?: Site | null
  /** A new site's client, when it is added from that client's page. */
  clientId?: number | null
}>()

const emit = defineEmits<{ close: []; saved: [site: Site] }>()

const { $t } = useFluent()
const queryCache = useWorkspaceQueryCache()
const { shown: clientsShown } = useClients()

const FIELDS = ['name', 'street', 'city', 'region', 'postal_code', 'country', 'notes'] as const
type Field = (typeof FIELDS)[number]

const form = ref<Record<Field, string>>(blank())
const residential = ref(false)
/** Who lives there, while it is a home. */
const resident = ref('')
const client = ref<number | null>(null)
const residentLabel = useId()
const saving = ref(false)
const error = ref<string | null>(null)
const nameError = ref<string | null>(null)

function blank(): Record<Field, string> {
  return { name: '', street: '', city: '', region: '', postal_code: '', country: '', notes: '' }
}

watch(
  () => props.show,
  (open) => {
    if (!open) return
    const next = blank()
    for (const field of FIELDS) next[field] = props.site?.[field] ?? ''
    form.value = next
    residential.value = props.site?.residential ?? false
    resident.value = props.site?.origin_person_uuid ?? ''
    client.value = props.site ? (props.site.client_id ?? null) : (props.clientId ?? null)
    error.value = null
    nameError.value = null
  },
  { immediate: true },
)

const editing = computed(() => !!props.site)
const title = computed(() => (editing.value ? $t('places-site-edit-title') : $t('places-site-add-title')))

const text = (field: Field): string | null => form.value[field].trim() || null

async function save(): Promise<void> {
  const name = form.value.name.trim()
  if (!name) {
    nameError.value = $t('places-site-name-required')
    return
  }
  saving.value = true
  error.value = null
  try {
    let saved: Site
    if (props.site) {
      // Only what changed: an untouched address keeps its pin.
      const edit: SiteEdit = {}
      if (name !== props.site.name) edit.name = name
      for (const field of ['street', 'city', 'region', 'postal_code', 'country', 'notes'] as const) {
        if (text(field) !== (props.site[field] ?? null)) edit[field] = text(field)
      }
      if (residential.value !== props.site.residential) edit.residential = residential.value
      // Off a home, a site keeps whose address it was made from.
      if (residential.value && (resident.value || null) !== props.site.origin_person_uuid) {
        edit.origin_person_uuid = resident.value || null
      }
      if (client.value !== (props.site.client_id ?? null)) edit.client_id = client.value
      saved = Object.keys(edit).length > 0 ? await placesService.updateSite(props.site.id, edit) : props.site
    } else {
      const body: SiteBody = {
        name,
        street: text('street'),
        city: text('city'),
        region: text('region'),
        postal_code: text('postal_code'),
        country: text('country'),
        notes: text('notes'),
        residential: residential.value,
        ...(residential.value && resident.value ? { origin_person_uuid: resident.value } : {}),
        ...(client.value != null ? { client_id: client.value } : {}),
      }
      saved = await placesService.createSite(body)
    }
    await queryCache.invalidateQueries({ key: ['places'] })
    emit('saved', saved)
  } catch (e) {
    error.value = extractErrorMessage(e, $t('places-save-failed'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <Modal :show="show" :title="title" size="md" @close="emit('close')">
    <form class="flex flex-col gap-4" data-testid="site-form" @submit.prevent="save">
      <AlertMessage v-if="error" type="error" :message="error" />

      <FormInput
        v-model="form.name"
        :label="$t('places-site-name')"
        :placeholder="$t('places-site-name-placeholder')"
        :error="nameError ?? undefined"
        required
        autofocus
        @input="nameError = null"
      />

      <ClientPicker
        v-if="clientsShown"
        v-model="client"
        :label="$t('places-site-client')"
        :description="$t('places-site-client-hint')"
        :none-label="$t('places-our-places')"
        size="md"
      />

      <fieldset class="flex flex-col gap-3">
        <legend class="sr-only">{{ $t('places-site-address') }}</legend>
        <FormInput
          v-model="form.street"
          :label="$t('places-site-street')"
          :description="$t('places-site-address-hint')"
          autocomplete="off"
        />
        <div class="grid grid-cols-2 gap-3 sm:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_minmax(0,1fr)]">
          <FormInput v-model="form.city" :label="$t('places-site-city')" class="col-span-2 sm:col-span-1" autocomplete="off" />
          <FormInput v-model="form.region" :label="$t('places-site-region')" autocomplete="off" />
          <FormInput v-model="form.postal_code" :label="$t('places-site-postal-code')" autocomplete="off" />
        </div>
        <FormInput v-model="form.country" :label="$t('places-site-country')" autocomplete="off" />
      </fieldset>

      <ToggleSwitch
        v-model="residential"
        :label="$t('places-site-residential')"
        :description="$t('places-site-residential-hint')"
      />

      <div v-if="residential" role="group" :aria-labelledby="residentLabel" class="flex flex-col gap-1.5" data-testid="site-form-resident">
        <span :id="residentLabel" class="text-sm font-medium text-primary">{{ $t('places-site-resident') }}</span>
        <UserPicker v-model="resident" type="requester" :placeholder="$t('places-site-resident-placeholder')" />
        <p class="text-xs text-secondary">{{ $t('places-site-resident-hint') }}</p>
      </div>

      <FormTextarea
        v-model="form.notes"
        :label="$t('places-notes-label')"
        :description="$t('places-notes-hint')"
        :rows="3"
        :max-rows="8"
      />
    </form>

    <template #footer>
      <div class="modal-actions">
        <Button variant="ghost" @click="emit('close')">{{ $t('common-cancel') }}</Button>
        <Button :loading="saving" data-testid="site-form-save" @click="save">
          {{ editing ? $t('common-save') : $t('places-add-place') }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
