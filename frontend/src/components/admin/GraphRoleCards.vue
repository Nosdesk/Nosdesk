<script setup lang="ts">
/**
 * Role-first editor for the Microsoft Graph group -> role mappings.
 *
 * One card per role (Admin, Agent), each holding the groups that grant it, plus
 * a locked "everyone else" card for Member. A group can hold one role, so a group
 * mapped elsewhere shows as unavailable in every picker, with the role it is
 * already on. The parent owns saving; this component only reports adds and removes.
 */
import { computed } from 'vue'
import { useFluent } from 'fluent-vue'
import Callout from '@/components/common/Callout.vue'
import Icon from '@/components/common/Icon.vue'
import IconButton from '@/components/common/IconButton.vue'
import SearchableDropdown from '@/components/common/SearchableDropdown.vue'
import StatusPill from '@/components/common/StatusPill.vue'
import type { DropdownOption } from '@/components/common/dropdownOption'

export type GraphRole = 'member' | 'agent' | 'admin'
export type GraphRoleRule = { group_name: string; role: GraphRole }

/** What the saved mappings would do if a sync ran now (`GET .../role-mappings/preview`). */
export type GraphRolePreview =
  | { enabled: false }
  | {
      enabled: true
      evaluated: number
      promoted: number
      demoted: number
      unchanged: number
      skipped_owner: number
      resulting: { admin: number; agent: number; member: number }
      groups: { group_name: string; members: number }[]
    }

const props = defineProps<{
  rules: GraphRoleRule[]
  /** Names of every synced Graph group. */
  groupNames: string[]
  preview: GraphRolePreview | null
  /** False for an admin who is not an owner: only an owner may map to Admin. */
  canGrantAdmin: boolean
}>()

const emit = defineEmits<{
  add: [role: GraphRole, groupName: string]
  remove: [role: GraphRole, groupName: string]
}>()

const { $t } = useFluent()

const mappedRoleOf = computed(() => new Map(props.rules.map((r) => [r.group_name, r.role])))

const memberCounts = computed(() => {
  const counts = new Map<string, number>()
  if (props.preview?.enabled) {
    for (const g of props.preview.groups) counts.set(g.group_name, g.members)
  }
  return counts
})

const roleTitle = (role: GraphRole) => $t(`admin-ldap-role-${role}`)
const tone = (role: GraphRole) => (role === 'admin' ? 'caution' : role === 'agent' ? 'info' : 'neutral')

const cards: { role: 'admin' | 'agent' }[] = [{ role: 'admin' }, { role: 'agent' }]

const groupsFor = (role: GraphRole) => props.rules.filter((r) => r.role === role).map((r) => r.group_name)
const isLocked = (role: GraphRole) => role === 'admin' && !props.canGrantAdmin

/** Every synced group; one already mapped is unavailable and says where it is. */
const optionsFor = computed<DropdownOption[]>(() =>
  props.groupNames.map((name) => {
    const taken = mappedRoleOf.value.get(name)
    return taken
      ? {
          value: name,
          label: name,
          disabled: true,
          description: $t('admin-msgraph-roles-already-mapped', { role: roleTitle(taken) }),
        }
      : { value: name, label: name }
  }),
)

function onPick(role: GraphRole, value: string | string[]) {
  const name = Array.isArray(value) ? value[0] : value
  if (name) emit('add', role, name)
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <div class="grid gap-3 md:grid-cols-2">
      <section
        v-for="card in cards"
        :key="card.role"
        class="flex flex-col gap-3 rounded-lg border border-default bg-surface p-3"
        :data-testid="`role-card-${card.role}`"
      >
        <header class="flex flex-col gap-1">
          <div class="flex items-center gap-2">
            <StatusPill :label="roleTitle(card.role)" :tone="tone(card.role)" size="sm" />
            <Icon v-if="isLocked(card.role)" name="lock" size="sm" class="text-tertiary" />
          </div>
          <p class="text-xs text-tertiary">{{ $t(`admin-msgraph-roles-${card.role}-desc`) }}</p>
        </header>

        <ul v-if="groupsFor(card.role).length" class="flex flex-wrap gap-2" :aria-label="roleTitle(card.role)">
          <li
            v-for="name in groupsFor(card.role)"
            :key="name"
            class="inline-flex items-center gap-1.5 rounded-full border border-default bg-surface-alt py-0.5 pl-3 pr-1 text-sm text-primary"
          >
            <span>{{ name }}</span>
            <span v-if="memberCounts.has(name)" class="text-xs text-tertiary">
              {{ $t('admin-msgraph-roles-members', { count: memberCounts.get(name) ?? 0 }) }}
            </span>
            <IconButton
              variant="ghost"
              size="xs"
              icon="close"
              :disabled="isLocked(card.role)"
              :label="$t('admin-msgraph-roles-remove-group', { group: name, role: roleTitle(card.role) })"
              @click="emit('remove', card.role, name)"
            />
          </li>
        </ul>
        <p v-else class="text-sm text-secondary">{{ $t('admin-msgraph-roles-group-empty') }}</p>

        <p v-if="isLocked(card.role)" class="text-xs text-tertiary">
          {{ $t('admin-msgraph-roles-owner-only') }}
        </p>
        <SearchableDropdown
          v-else
          model-value=""
          :options="optionsFor"
          :placeholder="$t('admin-msgraph-roles-add-group')"
          :empty-message="$t('admin-msgraph-roles-no-groups')"
          size="sm"
          @update:model-value="(v: string | string[]) => onPick(card.role, v)"
        />
      </section>
    </div>

    <section
      class="flex items-start gap-3 rounded-lg border border-dashed border-default p-3"
      data-testid="role-card-member"
    >
      <Icon name="lock" size="sm" class="mt-0.5 text-tertiary" />
      <div class="flex flex-col gap-1">
        <div class="flex items-center gap-2">
          <StatusPill :label="roleTitle('member')" tone="neutral" size="sm" />
          <span class="text-sm font-medium text-primary">{{ $t('admin-msgraph-roles-member-title') }}</span>
        </div>
        <p class="text-xs text-tertiary">{{ $t('admin-msgraph-roles-member-desc') }}</p>
      </div>
    </section>

    <section class="flex flex-col gap-2" data-testid="role-preview" aria-live="polite">
      <h3 class="text-xs font-medium uppercase tracking-wide text-tertiary">
        {{ $t('admin-msgraph-roles-preview-title') }}
      </h3>
      <p v-if="!preview" class="text-sm text-secondary">{{ $t('admin-msgraph-roles-preview-loading') }}</p>
      <p v-else-if="!preview.enabled" class="text-sm text-secondary">
        {{ $t('admin-msgraph-roles-preview-off') }}
      </p>
      <p v-else-if="preview.evaluated === 0" class="text-sm text-secondary">
        {{ $t('admin-msgraph-roles-preview-nobody') }}
      </p>
      <template v-else>
        <p class="text-sm text-primary">
          {{
            $t('admin-msgraph-roles-preview-summary', {
              promoted: preview.promoted,
              demoted: preview.demoted,
              unchanged: preview.unchanged,
            })
          }}
        </p>
        <p class="text-xs text-tertiary">
          {{
            $t('admin-msgraph-roles-preview-resulting', {
              admin: preview.resulting.admin,
              agent: preview.resulting.agent,
              member: preview.resulting.member,
            })
          }}
          <template v-if="preview.skipped_owner">
            ·
            {{ $t('admin-msgraph-roles-preview-owners', { count: preview.skipped_owner }) }}
          </template>
        </p>
        <Callout v-if="preview.demoted > 0" severity="warning">
          {{ $t('admin-msgraph-roles-preview-demote-warning', { count: preview.demoted }) }}
        </Callout>
      </template>
    </section>
  </div>
</template>
