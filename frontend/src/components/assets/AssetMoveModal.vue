<!--
Move an asset to a place (02-experience.md 7.2), or several at once from the
assets list. A small dialog on desktop, a sheet on a phone; "To" opens the
place picker.

The tick decides what kind of move it is: a new usual place, or a trip away
from the one it has. An asset's first place offers the site's client as
whose it is (decision A13: ownership is set by hand, so it is a line that
can be changed, never a silent copy); later moves leave the client alone. It starts ticked unless the asset is out for repair or
on loan, when it is away by definition. "When" is today unless changed, and
a past day fills history without moving the asset today if a later move
exists.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { assetPlaceKeys, assetPlaceService, type MoveAssetBody } from '@nosdesk/core/services/assetPlaceService'
import { useToastStore } from '@nosdesk/core/stores/toast'
import Modal from '@/components/Modal.vue'
import Button from '@/components/common/Button.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import DatePicker from '@/components/common/DatePicker.vue'
import FormInput from '@/components/common/FormInput.vue'
import PlaceField from '@/components/places/picker/PlaceField.vue'
import { moveTarget, type SiteChoice } from '@/components/places/picker/pickerModel'
import ClientPicker from '@/components/clients/ClientPicker.vue'
import { useClients } from '@/composables/useClients'
import * as pool from '@nosdesk/core/sync/pool'
import type { SiteRow } from '@nosdesk/core/types/places'
import { clientsService } from '@nosdesk/core/services/clientsService'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { extractErrorMessage } from '@/utils/errors'
import { momentOf, todayDay } from './assetTimeline'

const props = withDefaults(
  defineProps<{
    show: boolean
    /** One asset: its id and name. Left out for a bulk move. */
    assetId?: number | null
    assetName?: string
    /** A bulk move: every asset moves, or none does. */
    assetIds?: number[]
    /** The asset's status, for whether the move starts as a new usual
     *  place. A bulk move starts unticked. */
    status?: string | null
    onLoan?: boolean
    /** The site the asset is at, or the page Move was opened from: its
     *  locations lead the picker. */
    nearSiteId?: number | null
    /** The ticket the move is for. */
    ticketId?: number | null
    /** Whose the asset is now; null for the workspace's own. */
    clientId?: number | null
    /** The asset has no place yet: this move is its first. */
    firstMove?: boolean
  }>(),
  {
    assetId: null,
    assetName: '',
    assetIds: () => [],
    status: null,
    onLoan: false,
    nearSiteId: null,
    ticketId: null,
    clientId: null,
    firstMove: false,
  },
)

const emit = defineEmits<{ close: []; moved: [result: { moved: number[]; alreadyThere: number[] }] }>()

const { $t } = useFluent()
const t = (key: string, args?: Record<string, string | number>) => $t(key, args)
const toast = useToastStore()
const cache = useWorkspaceQueryCache()

const bulk = computed(() => props.assetId == null)
const count = computed(() => props.assetIds.length)

const to = ref<SiteChoice | null>(null)
const today = ref(todayDay())
const when = ref(today.value)
const note = ref('')
const usual = ref(true)
const submitting = ref(false)
const errorMessage = ref('')

// ---- Whose it is, on its first place ----------------------------------------

const clients = useClients()
/** One asset with no client and no place yet, once clients exist. */
const offersClient = computed(() => !bulk.value && props.firstMove && props.clientId == null && clients.shown.value)
const owner = ref<number | null>(null)
const ownerTouched = ref(false)
/** The chosen site's client, offered until someone picks another. */
watch(to, (choice) => {
  if (!offersClient.value || ownerTouched.value) return
  owner.value = choice ? (pool.get<SiteRow>('site', choice.siteId)?.client_id ?? null) : null
})
function pickOwner(id: number | null): void {
  ownerTouched.value = true
  owner.value = id
}

/** Away by definition: a move for one of these is a trip, not a new home. */
function startsAsUsual(): boolean {
  return !bulk.value && props.status !== 'in_repair' && props.status !== 'on_loan' && !props.onLoan
}

watch(
  () => props.show,
  (open) => {
    if (!open) return
    to.value = null
    today.value = todayDay()
    when.value = today.value
    note.value = ''
    usual.value = startsAsUsual()
    owner.value = null
    ownerTouched.value = false
    errorMessage.value = ''
  },
  { immediate: true },
)

const title = computed(() =>
  bulk.value ? t('asset-move-title-many', { count: count.value }) : t('asset-move-title', { name: props.assetName }),
)

/** The body as the routes take it. `occurred_at` goes only for another day
 *  than today: left alone, the server's clock dates the move. */
function body(): MoveAssetBody | null {
  const target = to.value ? moveTarget(to.value) : null
  if (!target) return null
  const out: MoveAssetBody = { ...target, sets_home: usual.value }
  if (when.value && when.value !== today.value) out.occurred_at = momentOf(when.value, '12:00')
  if (note.value.trim()) out.note = note.value.trim()
  if (props.ticketId != null) out.ticket_id = props.ticketId
  return out
}

async function submit(): Promise<void> {
  const b = body()
  if (!b || submitting.value) return
  submitting.value = true
  errorMessage.value = ''
  try {
    let moved: number[]
    let alreadyThere: number[]
    if (bulk.value) {
      const result = await assetPlaceService.moveMany(props.assetIds, b)
      moved = result.moved
      alreadyThere = result.already_there
      toast.success(
        alreadyThere.length
          ? t('asset-move-done-many-some', { moved: moved.length, there: alreadyThere.length })
          : t('asset-move-done-many', { count: moved.length }),
      )
    } else {
      const result = await assetPlaceService.move(props.assetId!, b)
      if (offersClient.value && owner.value != null) await clientsService.setAssetClient(props.assetId!, owner.value)
      moved = result.move ? [props.assetId!] : []
      alreadyThere = result.move ? [] : [props.assetId!]
      if (!result.move) toast.info(t('asset-move-already-there', { name: props.assetName, place: to.value!.label }))
    }
    for (const id of [...moved, ...alreadyThere]) {
      void cache.invalidateQueries({ key: assetPlaceKeys.forAsset(id) })
    }
    emit('moved', { moved, alreadyThere })
    emit('close')
  } catch (e) {
    errorMessage.value = extractErrorMessage(e, t('asset-move-failed'))
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <Modal :show="show" :title="title" size="sm" @close="emit('close')">
    <form class="flex flex-col gap-4" data-testid="asset-move" @submit.prevent="submit">
      <PlaceField
        v-model="to"
        :label="$t('asset-move-to')"
        :placeholder="$t('asset-move-to-placeholder')"
        :near-site-id="nearSiteId"
        :back-label="bulk ? $t('asset-move-back-many') : assetName"
      />
      <ClientPicker
        v-if="offersClient && to"
        :model-value="owner"
        :label="$t('asset-client-heading')"
        :description="$t('asset-move-client-hint')"
        :none-label="$t('asset-client-none')"
        size="sm"
        data-testid="asset-move-client"
        @update:model-value="pickOwner"
      />
      <DatePicker v-model="when" :label="$t('asset-move-when')" :max="today" />
      <FormInput v-model="note" :label="$t('asset-move-note')" :placeholder="$t('asset-move-note-placeholder')" maxlength="500" />
      <div class="flex flex-col gap-1">
        <div class="flex items-center max-md:min-h-11">
          <Checkbox
            v-model="usual"
            :label="bulk ? $t('asset-move-usual-many') : $t('asset-move-usual')"
          />
        </div>
        <p class="text-xs text-secondary max-md:text-sm">
          {{ usual ? $t(bulk ? 'asset-move-usual-on-many' : 'asset-move-usual-on') : $t(bulk ? 'asset-move-usual-off-many' : 'asset-move-usual-off') }}
        </p>
      </div>
      <p v-if="errorMessage" class="text-sm text-status-error" role="alert">{{ errorMessage }}</p>
    </form>

    <template #footer>
      <div class="modal-actions">
        <Button variant="secondary" @click="emit('close')">{{ $t('common-cancel') }}</Button>
        <Button :loading="submitting" :disabled="!to" data-testid="asset-move-submit" @click="submit">
          {{ $t('asset-move-submit') }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
