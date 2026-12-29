<script setup lang="ts">
/**
 * The results of a settings search: each a setting or a page, with where it
 * lives ("Administration › Regional settings"). Choosing one opens its page
 * at the row. With nothing found, the words carry on to the search of
 * everything, or to asking for it.
 *
 * The list is the listbox a `SettingsSearch` input controls; pointer and
 * keyboard both choose through `search.open`. It has two groups: what the
 * words matched, then "Related", the settings a topic the query names
 * suggests ("email" offers inbound and outbound mail), each saying why.
 */
import { useFluent } from 'fluent-vue'
import { useRouter } from 'vue-router'
import Icon from '@/components/common/Icon.vue'
import { useGlobalSearch } from '@/composables/useGlobalSearch'
import { helpLocation } from '@/router/helpRoute'
import { computed } from 'vue'
import type { SettingsSearchResult } from './settingsIndex'
import type { SettingsSearch } from './useSettingsSearch'

const props = withDefaults(defineProps<{ search: SettingsSearch; compact?: boolean }>(), {
  compact: false,
})

const fluent = useFluent()
const router = useRouter()
const globalSearch = useGlobalSearch()

function crumbs(areaKey: string, placeKey: string): string {
  const area = fluent.$t(areaKey)
  const place = fluent.$t(placeKey)
  return area === place ? area : `${area} › ${place}`
}

/** The two groups, each result with its place in the flat list the keys
 *  move through. */
const groups = computed(() => {
  const all = props.search.results.value.map((result, index) => ({ result, index }))
  const start = props.search.relatedStart.value
  const matches = start < 0 ? all : all.slice(0, start)
  const related = start < 0 ? [] : all.slice(start)
  return [
    { key: 'matches', labelKey: 'settings-search-group-matches', items: matches, showLabel: false },
    { key: 'related', labelKey: 'settings-search-group-related', items: related, showLabel: true },
  ].filter((g) => g.items.length > 0)
})

function secondLine(result: SettingsSearchResult): string {
  const where = crumbs(result.entry.areaKey, result.entry.placeKey)
  return result.related ? `${fluent.$t(result.related.reasonKey)} · ${where}` : where
}

function searchEverything(): void {
  const q = props.search.query.value
  globalSearch.openSearch()
  globalSearch.query.value = q
}

function askForIt(): void {
  props.search.clear()
  void router.push(helpLocation())
}
</script>

<template>
  <div v-if="search.hasQuery.value" data-test="settings-search-results">
    <!-- Announced as it changes, so a screen reader hears how many matched. -->
    <p class="sr-only" aria-live="polite">
      {{ $t('settings-search-count', { count: search.results.value.length }) }}
    </p>

    <div
      v-if="search.results.value.length > 0"
      :id="search.listId"
      role="listbox"
      :aria-label="$t('settings-search-results-label')"
      class="flex flex-col"
      :class="compact ? 'gap-2' : 'gap-4'"
    >
      <div
        v-for="group in groups"
        :key="group.key"
        role="group"
        :aria-labelledby="`${search.listId}-${group.key}`"
        class="flex flex-col gap-1"
        :data-test="`settings-search-group-${group.key}`"
      >
        <!-- The matches need no heading; it would say only "results". -->
        <span
          :id="`${search.listId}-${group.key}`"
          role="presentation"
          class="text-2xs font-semibold uppercase tracking-wider text-tertiary"
          :class="[group.showLabel ? '' : 'sr-only', compact ? 'px-2.5' : 'px-1']"
        >
          {{ $t(group.labelKey) }}
        </span>
        <ul
          role="presentation"
          class="flex flex-col"
          :class="compact ? 'gap-0.5' : 'bg-surface border border-default rounded-xl overflow-hidden divide-y divide-default'"
        >
          <li
            v-for="{ result, index } in group.items"
            :id="search.optionId(index)"
            :key="result.entry.id"
            role="option"
            :aria-selected="search.activeIndex.value === index"
            class="flex items-center gap-3 cursor-pointer"
            :class="[
              compact ? 'px-2.5 py-2 rounded-lg' : 'px-4 py-3',
              search.activeIndex.value === index ? 'bg-surface-hover' : 'hover:bg-surface-hover',
            ]"
            :data-test="`settings-search-result-${result.entry.id}`"
            @mousedown.prevent
            @mouseenter="search.setActive(index)"
            @click="search.open(result.entry)"
          >
            <span
              v-if="!compact"
              class="flex-shrink-0 h-8 w-8 rounded-lg flex items-center justify-center bg-accent/15 text-accent-on-tint"
            >
              <Icon :name="result.entry.icon" />
            </span>
            <span class="flex-1 min-w-0 flex flex-col">
              <span class="text-sm font-medium text-primary [overflow-wrap:anywhere]">{{ $t(result.entry.titleKey) }}</span>
              <span class="text-xs text-secondary [overflow-wrap:anywhere]">{{ secondLine(result) }}</span>
            </span>
            <Icon
              :name="result.entry.route ? 'chevronRight' : 'openExternal'"
              size="sm"
              class="flex-shrink-0 text-tertiary"
            />
          </li>
        </ul>
      </div>
    </div>

    <!-- Nothing found: say so, and keep the words moving. -->
    <div
      v-else
      :id="search.listId"
      class="flex flex-col gap-3"
      :class="compact ? 'px-2 py-3' : 'bg-surface border border-default rounded-xl px-4 py-4'"
      data-test="settings-search-empty"
    >
      <p class="text-sm text-primary [overflow-wrap:anywhere]">
        {{ $t('settings-search-none', { query: search.query.value.trim() }) }}
      </p>
      <div class="flex flex-col items-start gap-2 text-sm">
        <button type="button" class="text-accent hover:underline text-left" @click="searchEverything">
          {{ $t('settings-search-everything', { query: search.query.value.trim() }) }}
        </button>
        <button type="button" class="text-accent hover:underline text-left" @click="askForIt">
          {{ $t('settings-search-ask') }}
        </button>
      </div>
    </div>
  </div>
</template>
