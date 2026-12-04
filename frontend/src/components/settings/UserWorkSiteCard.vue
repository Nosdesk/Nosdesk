<!--
Where a person works (location 1.2): a site, and optionally a location
inside it, chosen through the place picker. A ticket's card suggests it
first for their tickets.

Staff set it for someone whose contact details they may edit, as they set
the person's client: an agent a requester's, an admin anyone's of the
workspace. The server refuses a home, and a site of another client than
the person's (`repository::places::work_sites`), so the picker offers
neither; their client's sites lead it.

Read from the person's row in the sync pool, where staff get
`work_site_id` and `work_location_id`, so it paints with the page. An
archived site stays theirs and says so.
-->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFluent } from 'fluent-vue'
import * as pool from '@nosdesk/core/sync/pool'
import { useAggregate, useEntity } from '@nosdesk/core/sync/composables'
import { clientsService } from '@nosdesk/core/services/clientsService'
import type { SiteRow } from '@nosdesk/core/types/places'
import AlertMessage from '@/components/common/AlertMessage.vue'
import SectionCard from '@/components/common/SectionCard.vue'
import PlacePath from '@/components/places/PlacePath.vue'
import PlaceField from '@/components/places/picker/PlaceField.vue'
import { fitsWorkSite, type SiteChoice } from '@/components/places/picker/pickerModel'
import { useClients } from '@/composables/useClients'
import { useWorkSites, type WorkSiteFields } from '@/composables/useWorkSites'
import { extractErrorMessage } from '@/utils/errors'

const props = withDefaults(
  defineProps<{
    uuid: string
    /** The viewer may change it; otherwise it reads as text. */
    editable: boolean
    /** The person's name, for the phone's back control. */
    name?: string
  }>(),
  { name: '' },
)

const { $t } = useFluent()
const clients = useClients()
const { placeOf } = useWorkSites()
const sites = useAggregate<SiteRow>('site')

const row = useEntity<WorkSiteFields & { client_id?: number | null }>('user', () => props.uuid)
const place = computed(() => placeOf(row.value))
const parts = computed(() => (place.value ? place.value.choice.label.split(' › ').map((name) => ({ name })) : []))
const placePage = computed(() => {
  const choice = place.value?.choice
  if (!choice) return null
  return choice.locationId == null ? `/places/${choice.siteId}` : `/places/${choice.siteId}/${choice.locationId}`
})

/** Their client's sites lead the picker, once the workspace has clients. */
const client = computed(() => {
  const id = row.value?.client_id
  if (id == null || !clients.shown.value) return null
  const found = clients.byId.value.get(id)
  if (!found) return null
  return { id: found.id, name: found.name, siteIds: sites.value.filter((s) => s.client_id === found.id).map((s) => s.id) }
})

/** Only what the server would take: no home, no other client's site. */
const fits = (site: SiteRow): boolean => fitsWorkSite(site, row.value?.client_id ?? null)

const saving = ref(false)
const error = ref<string | null>(null)

const model = computed<SiteChoice | null>({
  get: () => place.value?.choice ?? null,
  set: (next) => void change(next),
})

async function change(next: SiteChoice | null): Promise<void> {
  const before = { work_site_id: row.value?.work_site_id ?? null, work_location_id: row.value?.work_location_id ?? null }
  const after = { work_site_id: next?.siteId ?? null, work_location_id: next?.locationId ?? null }
  if (saving.value) return
  if (before.work_site_id === after.work_site_id && before.work_location_id === after.work_location_id) return
  saving.value = true
  error.value = null
  // At once on the page; the live stream sends the same a moment later.
  if (row.value) pool.patch('user', props.uuid, after)
  try {
    await clientsService.setPersonWorkSite(props.uuid, after.work_site_id, after.work_location_id)
  } catch (e) {
    if (row.value) pool.patch('user', props.uuid, before)
    error.value = extractErrorMessage(e, $t('user-work-site-save-failed'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <SectionCard content-padding="p-4" data-testid="user-work-site">
    <template #title>{{ $t('user-work-site-title') }}</template>
    <template v-if="placePage" #headerActions>
      <RouterLink :to="placePage" class="text-xs font-medium text-accent hover:underline">{{ $t('places-open-page') }}</RouterLink>
    </template>
    <div class="flex flex-col gap-2">
      <PlaceField
        v-if="editable"
        v-model="model"
        :label="$t('user-work-site-title')"
        hide-label
        :placeholder="$t('user-work-site-placeholder')"
        clearable
        :clear-label="$t('user-work-site-clear')"
        :client="client"
        :site-fits="fits"
        :disabled="saving"
        :back-label="name"
      />
      <p v-else-if="place" class="text-sm [overflow-wrap:anywhere]" data-testid="user-work-site-text">
        <PlacePath :parts="parts" />
      </p>
      <p v-else class="text-sm text-tertiary" data-testid="user-work-site-text">{{ $t('user-work-site-none') }}</p>
      <p class="text-xs text-secondary max-md:text-sm">
        {{ place?.archived ? $t('user-work-site-archived') : $t('user-work-site-hint') }}
      </p>
      <AlertMessage v-if="error" type="error" :message="error" />
    </div>
  </SectionCard>
</template>
