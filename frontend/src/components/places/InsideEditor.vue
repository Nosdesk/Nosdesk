<!--
The locations inside a site: arrange the ones it has, and add more.

Three ways to add, none of them a setup step:
- type names, one per line, indented to nest;
- pick from a catalogue of common layouts, tick what applies and rename
  freely (nothing is seeded into a workspace);
- take the names assets at no site still carry in their location text, with
  how many say each, and optionally move those assets in. The same strings,
  read the same way, as Places' typed locations (`typedLocations`).

Arranging is a row's own buttons: up and down among its siblings, in under
the row above, out beside its parent, rename, delete. Deleting a location
takes the ones inside it too, so it asks first and says how many.

The editor reads the site's locations over REST and reads them again after
each write, so a row moves the moment the server has it.
-->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useFluent } from 'fluent-vue'
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { placesKeys, placesService } from '@nosdesk/core/services/placesService'
import type { SiteLocation } from '@nosdesk/core/types/places'
import Modal from '@/components/Modal.vue'
import AlertMessage from '@/components/common/AlertMessage.vue'
import Button from '@/components/common/Button.vue'
import Checkbox from '@/components/common/Checkbox.vue'
import ConfirmModal from '@/components/common/ConfirmModal.vue'
import FormTextarea from '@/components/common/FormTextarea.vue'
import IconButton from '@/components/common/IconButton.vue'
import SegmentedControl from '@/components/common/SegmentedControl.vue'
import ToggleSwitch from '@/components/common/ToggleSwitch.vue'
import { extractErrorMessage } from '@/utils/errors'
import { LOCATION_CATALOGUE, pickedOutline, type CataloguePick } from './locationCatalogue'
import TypedLocationList from './TypedLocationList.vue'
import { rowsMoved, typedLocations, type TypedAsset } from './typedLocations'
import {
  arrangeLocation,
  childrenByParent,
  outlineText,
  withinLocation,
  type ArrangeAction,
  type Translate,
} from './placesModel'

export type InsideTab = 'arrange' | 'type' | 'catalogue' | 'assets'

const props = defineProps<{
  show: boolean
  siteId: number
  siteName: string
  /** New locations go inside this one; null for the top of the site. */
  parentId?: number | null
  /** The parent's name, when there is one. */
  parentName?: string | null
  /** Where the editor opens. */
  startTab?: InsideTab
}>()

const emit = defineEmits<{ close: [] }>()

const { $t } = useFluent()
const t = $t as Translate
const queryCache = useWorkspaceQueryCache()

const tab = ref<InsideTab>('type')
const busy = ref(false)
const error = ref<string | null>(null)
const done = ref<string | null>(null)

const locationsQuery = useWorkspaceQuery({
  key: () => placesKeys.locations(props.siteId),
  query: () => placesService.listLocations(props.siteId),
  enabled: () => props.show,
})
const locations = computed<SiteLocation[]>(() =>
  Array.isArray(locationsQuery.data.value) ? locationsQuery.data.value : [],
)

watch(
  () => props.show,
  (open) => {
    if (!open) return
    tab.value = props.startTab ?? 'type'
    error.value = null
    done.value = null
    outline.value = ''
    layoutId.value = null
    tickedKeys.value = new Set()
    added.value = new Set()
  },
  { immediate: true },
)

const tabs = computed(() => [
  { value: 'arrange' as const, label: t('places-inside-tab-arrange') },
  { value: 'type' as const, label: t('places-inside-tab-type') },
  { value: 'catalogue' as const, label: t('places-inside-tab-catalogue') },
  { value: 'assets' as const, label: t('places-inside-tab-assets') },
])

const into = computed(() => props.parentName ?? props.siteName)

async function run(work: () => Promise<string | null>): Promise<void> {
  busy.value = true
  error.value = null
  done.value = null
  try {
    done.value = await work()
    await locationsQuery.refetch()
    await queryCache.invalidateQueries({ key: ['places', 'site', props.siteId, 'brief'] })
  } catch (e) {
    error.value = extractErrorMessage(e, t('places-save-failed'))
  } finally {
    busy.value = false
  }
}

function addedText(created: number, reused: number): string {
  return reused > 0
    ? t('places-inside-added-reused', { count: created, reused })
    : t('places-inside-added', { count: created })
}

// ---- Type -------------------------------------------------------------------

const outline = ref('')
function addOutline(text: string): Promise<void> {
  return run(async () => {
    const placed = await placesService.createLocationsFromOutline(props.siteId, text, props.parentId ?? null)
    outline.value = ''
    layoutId.value = null
    const created = placed.filter((p) => p.created).length
    return addedText(created, placed.length - created)
  })
}

// ---- Catalogue --------------------------------------------------------------

const layoutId = ref<string | null>(null)
const picks = ref<CataloguePick[]>([])
function chooseLayout(id: string): void {
  const layout = LOCATION_CATALOGUE.find((l) => l.id === id)
  if (!layout) return
  layoutId.value = id
  picks.value = layout.items.map((item) => ({
    key: item.key,
    depth: item.depth,
    name: t(`places-catalogue-${id}-${item.key}`),
    ticked: true,
  }))
}
const picked = computed(() => pickedOutline(picks.value))

// ---- From assets ------------------------------------------------------------

const assets = useAggregate<TypedAsset>('asset')
/** Strings added with their assets moved in: off the list before the pool
 *  catches up. */
const added = ref<Set<string>>(new Set())
const suggestions = computed(() => typedLocations(assets.value).filter((r) => !added.value.has(r.key)))
const tickedKeys = ref<Set<string>>(new Set())
const tickedRows = computed(() => suggestions.value.filter((r) => tickedKeys.value.has(r.key)))
const moveAssets = ref(true)
function tickText(key: string, on: boolean): void {
  const next = new Set(tickedKeys.value)
  if (on) next.add(key)
  else next.delete(key)
  tickedKeys.value = next
}
function addFromAssets(): Promise<void> {
  return run(async () => {
    const rows = tickedRows.value
    const made = await placesService.locationsFromText(props.siteId, rows.map((r) => r.text), props.parentId ?? null, moveAssets.value)
    tickedKeys.value = new Set()
    const emptied = rowsMoved(rows, made.flatMap((m) => m.moved_asset_ids))
    added.value = new Set([...added.value, ...emptied.map((r) => r.key)])
    const created = made.filter((m) => m.created).length
    const moved = made.reduce((n, m) => n + m.moved_asset_ids.length, 0)
    const text = addedText(created, made.length - created)
    return moved > 0 ? `${text} ${t('places-inside-moved-assets', { count: moved })}` : text
  })
}

// ---- Arrange ----------------------------------------------------------------

/** The site's locations in outline order, each with its level. */
const rows = computed(() => {
  const live = locations.value.filter((l) => !l.archived_at)
  const children = childrenByParent(live)
  const out: { location: SiteLocation; level: number; can: Record<ArrangeAction, boolean> }[] = []
  const walk = (parentId: number | null, level: number) => {
    for (const row of children.get(parentId) ?? []) {
      const location = row as SiteLocation
      out.push({
        location,
        level,
        can: {
          up: arrangeLocation(live, location.id, 'up').length > 0,
          down: arrangeLocation(live, location.id, 'down').length > 0,
          in: arrangeLocation(live, location.id, 'in').length > 0,
          out: arrangeLocation(live, location.id, 'out').length > 0,
        },
      })
      walk(location.id, level + 1)
    }
  }
  walk(null, 0)
  return out
})

function arrange(id: number, action: ArrangeAction): Promise<void> {
  const moves = arrangeLocation(locations.value, id, action)
  if (moves.length === 0) return Promise.resolve()
  return run(async () => {
    for (const move of moves) {
      const { id: locationId, ...edit } = move
      await placesService.updateLocation(locationId, edit)
    }
    return null
  })
}

const renaming = ref<number | null>(null)
const renameText = ref('')
function startRename(location: SiteLocation): void {
  renaming.value = location.id
  renameText.value = location.name
}
function saveRename(location: SiteLocation): Promise<void> {
  const name = renameText.value.trim()
  renaming.value = null
  if (!name || name === location.name) return Promise.resolve()
  return run(async () => {
    await placesService.updateLocation(location.id, { name })
    return null
  })
}

const deleting = ref<SiteLocation | null>(null)
const deletingInside = computed(() =>
  deleting.value ? withinLocation(deleting.value.id, locations.value).size - 1 : 0,
)
function confirmDelete(): Promise<void> {
  const location = deleting.value
  deleting.value = null
  if (!location) return Promise.resolve()
  return run(async () => {
    await placesService.deleteLocation(location.id)
    return null
  })
}
</script>

<template>
  <Modal :show="show" :title="$t('places-inside-title', { name: siteName })" size="lg" @close="emit('close')">
    <div class="flex flex-col gap-4" data-testid="inside-editor">
      <SegmentedControl v-model="tab" :options="tabs" :aria-label="$t('places-inside-tabs')" size="sm" class="self-start" />

      <AlertMessage v-if="error" type="error" :message="error" />
      <p v-else-if="done" class="text-sm text-secondary" role="status" data-testid="inside-done">{{ done }}</p>

      <!-- Arrange -->
      <div v-if="tab === 'arrange'" class="flex flex-col gap-2">
        <p v-if="rows.length === 0" class="text-sm text-secondary">{{ $t('places-inside-none') }}</p>
        <ul v-else class="flex flex-col divide-y divide-default rounded-lg border border-default" data-testid="inside-arrange">
          <li
            v-for="{ location, level, can } in rows"
            :key="location.id"
            class="flex min-h-11 items-center gap-1 py-1 pr-1"
            :style="{ paddingLeft: `${0.75 + level * 1.25}rem` }"
          >
            <form v-if="renaming === location.id" class="flex min-w-0 flex-1 items-center gap-2" @submit.prevent="saveRename(location)">
              <input
                v-model="renameText"
                class="min-w-0 flex-1 rounded-md border border-field bg-surface-alt px-2 py-1 text-sm text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent pointer-coarse:text-base"
                :aria-label="$t('places-inside-rename', { name: location.name })"
                autofocus
                @keydown.esc.stop="renaming = null"
              />
              <Button type="submit" size="sm" variant="secondary">{{ $t('common-save') }}</Button>
            </form>
            <template v-else>
              <span class="min-w-0 flex-1 truncate text-sm text-primary">{{ location.name }}</span>
              <IconButton size="sm" icon="arrowUp" :label="$t('places-inside-move-up', { name: location.name })" :disabled="busy || !can.up" @click="arrange(location.id, 'up')" />
              <IconButton size="sm" icon="arrowDown" :label="$t('places-inside-move-down', { name: location.name })" :disabled="busy || !can.down" @click="arrange(location.id, 'down')" />
              <IconButton size="sm" icon="arrowLeft" :label="$t('places-inside-move-out', { name: location.name })" :disabled="busy || !can.out" @click="arrange(location.id, 'out')" />
              <IconButton size="sm" icon="arrowRight" :label="$t('places-inside-move-in', { name: location.name })" :disabled="busy || !can.in" @click="arrange(location.id, 'in')" />
              <IconButton size="sm" icon="rename" :label="$t('places-inside-rename', { name: location.name })" :disabled="busy" @click="startRename(location)" />
              <IconButton size="sm" icon="trash" :label="$t('common-delete-item-aria', { name: location.name })" :disabled="busy" @click="deleting = location" />
            </template>
          </li>
        </ul>
      </div>

      <!-- Type -->
      <div v-else-if="tab === 'type'" class="flex flex-col gap-3">
        <FormTextarea
          v-model="outline"
          :label="$t('places-inside-type-label', { name: into })"
          :description="$t('places-inside-type-hint')"
          :placeholder="$t('places-inside-type-placeholder')"
          :rows="6"
          :max-rows="14"
          mono
        />
        <Button class="self-start" :loading="busy" :disabled="outline.trim() === ''" data-testid="inside-add-outline" @click="addOutline(outline)">
          {{ $t('places-inside-add') }}
        </Button>
      </div>

      <!-- Catalogue -->
      <div v-else-if="tab === 'catalogue'" class="flex flex-col gap-3">
        <p class="text-sm text-secondary">{{ $t('places-inside-catalogue-hint') }}</p>
        <div class="flex flex-wrap gap-1.5" role="group" :aria-label="$t('places-inside-tab-catalogue')">
          <button
            v-for="layout in LOCATION_CATALOGUE"
            :key="layout.id"
            type="button"
            class="rounded-full border px-3 py-1 text-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent pointer-coarse:py-1.5"
            :class="layoutId === layout.id ? 'border-strong bg-surface-hover font-medium text-primary' : 'border-default text-secondary hover:bg-surface-alt hover:text-primary'"
            :aria-pressed="layoutId === layout.id"
            :data-testid="`catalogue-${layout.id}`"
            @click="chooseLayout(layout.id)"
          >{{ $t(`places-catalogue-${layout.id}`) }}</button>
        </div>
        <template v-if="layoutId">
          <ul class="flex max-w-md flex-col gap-1.5">
            <li v-for="pick in picks" :key="pick.key" class="flex items-center gap-2" :style="{ paddingLeft: `${pick.depth * 1.5}rem` }">
              <Checkbox v-model="pick.ticked" :aria-label="pick.name" />
              <input
                v-model="pick.name"
                class="min-w-0 flex-1 rounded-md border border-field bg-surface-alt px-2 py-1 text-sm text-primary focus:outline-none focus-visible:ring-2 focus-visible:ring-accent disabled:opacity-50 pointer-coarse:text-base"
                :disabled="!pick.ticked"
                :aria-label="$t('places-inside-catalogue-name', { name: pick.name })"
              />
            </li>
          </ul>
          <Button class="self-start" :loading="busy" :disabled="picked.length === 0" data-testid="inside-add-catalogue" @click="addOutline(outlineText(picked))">
            {{ $t('places-inside-add-count', { count: picked.length }) }}
          </Button>
        </template>
      </div>

      <!-- From what assets already say -->
      <div v-else class="flex flex-col gap-3">
        <p class="text-sm text-secondary">{{ $t('places-inside-assets-hint', { name: into }) }}</p>
        <p v-if="suggestions.length === 0" class="text-sm text-secondary">
          {{ $t('places-inside-assets-none') }}
        </p>
        <template v-else>
          <TypedLocationList :rows="suggestions" :ticked="tickedKeys" :disabled="busy" data-testid="inside-suggestions" @tick="tickText" />
          <ToggleSwitch v-model="moveAssets" :label="$t('places-inside-assets-move')" :description="$t('places-inside-assets-move-hint')" size="sm" />
          <Button class="self-start" :loading="busy" :disabled="tickedRows.length === 0" data-testid="inside-add-assets" @click="addFromAssets">
            {{ $t('places-inside-add-count', { count: tickedRows.length }) }}
          </Button>
        </template>
      </div>
    </div>

    <template #footer>
      <div class="modal-actions">
        <Button variant="ghost" @click="emit('close')">{{ $t('places-inside-done') }}</Button>
      </div>
    </template>
  </Modal>

  <ConfirmModal
    :show="deleting !== null"
    :title="$t('places-inside-delete-title', { name: deleting?.name ?? '' })"
    :message="deletingInside > 0 ? $t('places-inside-delete-body-inside', { count: deletingInside }) : $t('places-inside-delete-body')"
    :confirm-label="$t('common-delete')"
    variant="danger"
    @confirm="confirmDelete"
    @close="deleting = null"
  />
</template>
