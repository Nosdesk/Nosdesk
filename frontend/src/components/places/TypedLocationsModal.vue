<!--
Typed locations: the words assets carried for where they were before
places existed, sorted into places from Places. What every upgraded
workspace meets first, so it is reached from the empty Places page and from
a quiet line in the list until nothing is left to sort.

Each string is listed once with how many assets at no site carry it. Tick
strings, then:
- put them inside a site (or a location in one) through the place picker:
  each becomes a location there and its assets move in, as the Inside
  editor's "From assets" does (`locations/from-text`);
- or make the one ticked a site of its own, named from it, with an address
  from the place picker if one is wanted, and its assets moved there
  (`sites/from-text`);
- or, for a string that already names a site (which can't be made a site
  again under that name), move its assets to that site itself, from the
  row's own "Move to" (`sites/{id}/from-text`).
Each is one request: the server makes the place and moves the assets in
one transaction, so a refusal moves nothing. Moved assets keep their text
as a note, and the asset's place becomes its usual place too.

Leaving a string is doing nothing with it: it stays on its assets and on
the list. A string whose assets all moved leaves the list at once; the pool
confirms it as the moves arrive.
-->
<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { placesService } from '@nosdesk/core/services/placesService'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import FormInput from '@/components/common/FormInput.vue'
import Icon from '@/components/common/Icon.vue'
import ClientPicker from '@/components/clients/ClientPicker.vue'
import { useClients } from '@/composables/useClients'
import { errorCode, extractErrorMessage } from '@/utils/errors'
import PlacePickerHost from './picker/PlacePickerHost.vue'
import { siteFromChoice, type PlaceChoice, type SiteChoice } from './picker/pickerModel'
import type { Translate } from './placesModel'
import TypedLocationList, { type TypedRowAction } from './TypedLocationList.vue'
import {
  insideDoneText,
  moveDoneText,
  rowsMoved,
  siteDoneText,
  sitesNamed,
  type NamedSite,
  type TypedLocation,
} from './typedLocations'

const props = withDefaults(
  defineProps<{
    show: boolean
    /** The strings waiting for a place (`typedLocations`). */
    rows: readonly TypedLocation[]
    /** The workspace's sites: a string that already names one moves its
     *  assets there instead of becoming a site. */
    sites?: readonly NamedSite[]
  }>(),
  { sites: () => [] },
)

const emit = defineEmits<{ close: [] }>()

const { $t } = useFluent()
const t = $t as Translate
const queryCache = useWorkspaceQueryCache()
const { shown: clientsShown, nameOf: clientNameOf } = useClients()
const id = useId()

type Step = 'list' | 'site'
const step = ref<Step>('list')
const busy = ref(false)
const error = ref<string | null>(null)
const done = ref<string | null>(null)
const ticked = ref<Set<string>>(new Set())
/** Sorted while this is open: off the list before the pool catches up. */
const sorted = ref<Set<string>>(new Set())

watch(
  () => props.show,
  (open) => {
    if (!open) return
    step.value = 'list'
    error.value = null
    done.value = null
    ticked.value = new Set()
    sorted.value = new Set()
  },
  { immediate: true },
)

const waiting = computed(() => props.rows.filter((r) => !sorted.value.has(r.key)))
const tickedRows = computed(() => waiting.value.filter((r) => ticked.value.has(r.key)))

function tick(key: string, on: boolean): void {
  const next = new Set(ticked.value)
  if (on) next.add(key)
  else next.delete(key)
  ticked.value = next
}

/** Off the list: the rows whose assets all moved. */
function markSorted(rows: readonly TypedLocation[], movedIds: Iterable<number>): void {
  sorted.value = new Set([...sorted.value, ...rowsMoved(rows, movedIds).map((r) => r.key)])
  ticked.value = new Set()
}

// ---- Inside a site ----------------------------------------------------------

const insideOpen = ref(false)
const insideAnchor = ref<HTMLElement | null>(null)

async function putInside(choice: PlaceChoice): Promise<void> {
  insideOpen.value = false
  const rows = tickedRows.value
  if (choice.kind !== 'site' || rows.length === 0) return
  busy.value = true
  error.value = null
  done.value = null
  try {
    const made = await placesService.locationsFromText(
      choice.siteId,
      rows.map((r) => r.text),
      choice.locationId,
      true,
    )
    markSorted(rows, made.flatMap((m) => m.moved_asset_ids))
    done.value = insideDoneText(made, choice.label, t)
    await queryCache.invalidateQueries({ key: ['places'] })
  } catch (e) {
    error.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    busy.value = false
  }
}

// ---- To a site that has its name ---------------------------------------------

/** A site's name, its client first once the workspace has clients, so two
 *  clients' "Head office" read apart. */
function siteLabel(site: NamedSite): string {
  const client = clientsShown.value ? clientNameOf(site.client_id) : null
  return client ? `${client} › ${site.name}` : site.name
}

/** "Move to Head office", once for each live site the string names. */
function rowActions(row: TypedLocation): TypedRowAction[] {
  return sitesNamed(row, props.sites).map((site) => ({
    key: `move-${site.id}`,
    label: t('places-typed-move-to', { site: siteLabel(site) }),
  }))
}

async function moveToSite(row: TypedLocation, action: string): Promise<void> {
  const site = sitesNamed(row, props.sites).find((s) => `move-${s.id}` === action)
  if (!site || busy.value) return
  busy.value = true
  error.value = null
  done.value = null
  try {
    const moved = await placesService.textToSite(site.id, row.text)
    markSorted([row], moved.moved_asset_ids)
    done.value = moveDoneText(moved, siteLabel(site), t)
    await queryCache.invalidateQueries({ key: ['places'] })
  } catch (e) {
    error.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    busy.value = false
  }
}

// ---- A site of its own ------------------------------------------------------

const siteRow = ref<TypedLocation | null>(null)
const name = ref('')
const nameError = ref('')
const client = ref<number | null>(null)
const address = ref<Exclude<PlaceChoice, SiteChoice> | null>(null)
const addressOpen = ref(false)
const addressAnchor = ref<HTMLElement | null>(null)

function startSite(): void {
  const [row] = tickedRows.value
  if (!row || tickedRows.value.length !== 1) return
  siteRow.value = row
  name.value = row.text
  nameError.value = ''
  client.value = null
  address.value = null
  error.value = null
  done.value = null
  step.value = 'site'
}

function onAddress(choice: PlaceChoice): void {
  addressOpen.value = false
  if (choice.kind !== 'site') address.value = choice
}

async function makeSite(): Promise<void> {
  const row = siteRow.value
  if (!row || busy.value) return
  const trimmed = name.value.trim()
  if (!trimmed) {
    nameError.value = t('places-site-name-required')
    return
  }
  busy.value = true
  error.value = null
  try {
    const { body, pinAfter } = address.value ? siteFromChoice(address.value, trimmed) : { body: { name: trimmed }, pinAfter: null }
    const made = await placesService.siteFromText({
      text: row.text,
      name: trimmed,
      street: body.street ?? null,
      city: body.city ?? null,
      region: body.region ?? null,
      postal_code: body.postal_code ?? null,
      country: body.country ?? null,
      residential: body.residential ?? false,
      client_id: clientsShown.value ? client.value : null,
      pin: pinAfter,
      move_assets: true,
    })
    markSorted([row], made.moved_asset_ids)
    done.value = siteDoneText(made, t)
    step.value = 'list'
    siteRow.value = null
    await queryCache.invalidateQueries({ key: ['places'] })
  } catch (e) {
    const message = extractErrorMessage(e, t('places-save-failed'))
    if (errorCode(e) === 'NAME_TAKEN') nameError.value = t('places-typed-name-taken')
    else error.value = message
  } finally {
    busy.value = false
  }
}

const title = computed(() =>
  step.value === 'site' && siteRow.value ? t('places-typed-site-title', { text: siteRow.value.text }) : t('places-typed-title'),
)

function back(): void {
  step.value = 'list'
  error.value = null
}
</script>

<template>
  <Modal :show="show" :title="title" size="lg" @close="emit('close')">
    <!-- The strings, and what to do with the ticked ones. -->
    <div v-if="step === 'list'" class="flex flex-col gap-4" data-testid="typed-sort">
      <p class="text-sm text-secondary max-md:text-base">{{ $t('places-typed-hint') }}</p>
      <AlertMessage v-if="error" type="error" :message="error" />
      <p v-else-if="done" class="text-sm text-primary max-md:text-base" role="status" data-testid="typed-done">{{ done }}</p>

      <p v-if="waiting.length === 0" class="text-sm text-secondary max-md:text-base" data-testid="typed-none">{{ $t('places-typed-none') }}</p>
      <template v-else>
        <TypedLocationList :rows="waiting" :ticked="ticked" :disabled="busy" :actions="rowActions" @tick="tick" @act="moveToSite" />
        <div class="flex flex-col gap-2">
          <div class="flex flex-wrap items-center gap-2">
            <div ref="insideAnchor" class="inline-flex">
              <Button
                variant="secondary"
                size="sm"
                :loading="busy"
                :disabled="busy || tickedRows.length === 0"
                data-testid="typed-put-inside"
                @click="insideOpen = !insideOpen"
              >
                {{ tickedRows.length ? $t('places-typed-put-inside-count', { count: tickedRows.length }) : $t('places-typed-put-inside') }}
              </Button>
            </div>
            <Button
              variant="secondary"
              size="sm"
              :disabled="busy || tickedRows.length !== 1"
              data-testid="typed-make-site"
              @click="startSite"
            >
              {{ $t('places-typed-make-site') }}
            </Button>
          </div>
          <p class="text-xs text-secondary max-md:text-sm">{{ $t('places-typed-leave-hint') }}</p>
        </div>
      </template>
    </div>

    <!-- One string made a site: its name, whose it is, and where. -->
    <form v-else-if="siteRow" class="flex flex-col gap-4" data-testid="typed-site" @submit.prevent="makeSite">
      <p class="text-sm text-secondary max-md:text-base">
        {{ $t('places-typed-site-hint', { count: siteRow.assetIds.length, text: siteRow.text }) }}
      </p>
      <AlertMessage v-if="error" type="error" :message="error" />
      <FormInput
        v-model="name"
        :label="$t('places-site-name')"
        :error="nameError || undefined"
        required
        maxlength="200"
        data-testid="typed-site-name"
        @input="nameError = ''"
      />
      <ClientPicker
        v-if="clientsShown"
        v-model="client"
        :label="$t('places-site-client')"
        :description="$t('places-site-client-hint')"
        :none-label="$t('places-our-places')"
        size="md"
      />
      <div class="flex flex-col gap-1.5">
        <span :id="`${id}-address`" class="text-xs font-medium uppercase tracking-wide text-tertiary">{{ $t('places-site-address') }}</span>
        <div class="flex items-center gap-2">
          <button
            ref="addressAnchor"
            type="button"
            class="flex min-h-9 w-full min-w-0 items-center justify-between gap-2 rounded-lg border border-field bg-surface-alt px-3 py-1.5 text-left text-sm transition-colors hover:border-strong focus:outline-none focus-visible:border-accent focus-visible:ring-2 focus-visible:ring-accent max-md:min-h-11 max-md:text-base"
            aria-haspopup="dialog"
            :aria-expanded="addressOpen"
            :aria-labelledby="`${id}-address ${id}-address-value`"
            data-testid="typed-site-address"
            @click="addressOpen = !addressOpen"
          >
            <span :id="`${id}-address-value`" class="min-w-0 flex-1 [overflow-wrap:anywhere]" :class="address ? 'text-primary' : 'text-tertiary'">
              {{ address ? address.label : $t('places-typed-address-add') }}
            </span>
            <Icon name="chevronDown" size="xs" class="shrink-0 text-tertiary max-md:hidden" />
          </button>
          <button
            v-if="address"
            type="button"
            class="shrink-0 rounded p-1 text-tertiary transition-colors hover:bg-surface-hover hover:text-primary max-md:p-2.5"
            :aria-label="$t('places-typed-address-clear')"
            :title="$t('places-typed-address-clear')"
            data-testid="typed-site-address-clear"
            @click="address = null"
          >
            <Icon name="close" size="sm" />
          </button>
        </div>
        <p class="text-xs text-secondary max-md:text-sm">{{ $t('places-typed-address-hint') }}</p>
      </div>
    </form>

    <template #footer>
      <div class="modal-actions">
        <template v-if="step === 'site'">
          <Button variant="ghost" :disabled="busy" @click="back">{{ $t('places-typed-back') }}</Button>
          <Button :loading="busy" data-testid="typed-site-save" @click="makeSite">{{ $t('places-typed-make-site-save') }}</Button>
        </template>
        <Button v-else variant="ghost" @click="emit('close')">{{ $t('places-inside-done') }}</Button>
      </div>
    </template>
  </Modal>

  <PlacePickerHost
    :open="insideOpen"
    :anchor="insideAnchor"
    accepts="site"
    placement="bottom-start"
    @close="insideOpen = false"
    @choose="putInside"
  />
  <PlacePickerHost
    :open="addressOpen"
    :anchor="addressAnchor"
    accepts="address"
    placement="bottom-start"
    @close="addressOpen = false"
    @choose="onAddress"
  />
</template>
