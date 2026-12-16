import { afterEach, describe, expect, it } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import GraphRoleCards, {
  type GraphRolePreview,
  type GraphRoleRule,
} from '@/components/admin/GraphRoleCards.vue'
import SearchableDropdown from '@/components/common/SearchableDropdown.vue'

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  added.length = 0
  removed.length = 0
})

const rules: GraphRoleRule[] = [
  { group_name: 'Helpdesk Admins', role: 'admin' },
  { group_name: 'Helpdesk Agents', role: 'agent' },
]
const groupNames = ['Helpdesk Admins', 'Helpdesk Agents', 'Finance']

const livePreview = (over: Partial<Extract<GraphRolePreview, { enabled: true }>> = {}): GraphRolePreview => ({
  enabled: true,
  evaluated: 20,
  promoted: 3,
  demoted: 0,
  unchanged: 17,
  skipped_owner: 1,
  resulting: { admin: 2, agent: 6, member: 12 },
  groups: [
    { group_name: 'Helpdesk Admins', members: 2 },
    { group_name: 'Helpdesk Agents', members: 6 },
  ],
  ...over,
})

const added: unknown[][] = []
const removed: unknown[][] = []

function mountCards(props: Record<string, unknown> = {}) {
  wrapper = mountWithProviders(GraphRoleCards, {
    rules,
    groupNames,
    preview: livePreview(),
    canGrantAdmin: true,
    onAdd: (...args: unknown[]) => added.push(args),
    onRemove: (...args: unknown[]) => removed.push(args),
    ...props,
  })
  return wrapper
}

describe('GraphRoleCards', () => {
  it('lists each group under the role it grants, with the locked Member card after', () => {
    const w = mountCards()
    expect(w.get('[data-testid="role-card-admin"]').text()).toContain('Helpdesk Admins')
    expect(w.get('[data-testid="role-card-admin"]').text()).not.toContain('Helpdesk Agents')
    expect(w.get('[data-testid="role-card-agent"]').text()).toContain('Helpdesk Agents')
    expect(w.get('[data-testid="role-card-member"]').text()).toContain('admin-msgraph-roles-member-title')
  })

  it('shows how many people each mapped group holds once the preview is loaded', () => {
    const w = mountCards()
    expect(w.get('[data-testid="role-card-admin"]').text()).toContain('admin-msgraph-roles-members')
    const noPreview = mountWithProviders(GraphRoleCards, { rules, groupNames, preview: null, canGrantAdmin: true })
    expect(noPreview.get('[data-testid="role-card-admin"]').text()).not.toContain('admin-msgraph-roles-members')
    noPreview.unmount()
  })

  it('reports a picked group against the card it was picked in', () => {
    const w = mountCards()
    const [adminPicker, agentPicker] = w.findAllComponents(SearchableDropdown)
    agentPicker.vm.$emit('update:modelValue', 'Finance')
    adminPicker.vm.$emit('update:modelValue', 'Finance')
    expect(added).toEqual([
      ['agent', 'Finance'],
      ['admin', 'Finance'],
    ])
  })

  it('makes a group that is already mapped unavailable in every picker, naming where it is', () => {
    const w = mountCards()
    for (const picker of w.findAllComponents(SearchableDropdown)) {
      const options = picker.props('options') as { value: string; disabled?: boolean; description?: string }[]
      const byName = Object.fromEntries(options.map((o) => [o.value, o]))
      expect(byName['Helpdesk Admins'].disabled).toBe(true)
      expect(byName['Helpdesk Admins'].description).toBe('admin-msgraph-roles-already-mapped')
      expect(byName['Helpdesk Agents'].disabled).toBe(true)
      expect(byName['Finance'].disabled).toBeUndefined()
    }
  })

  it('removes a group from the role it sits in', async () => {
    const w = mountCards()
    const remove = w
      .get('[data-testid="role-card-agent"]')
      .get('button[aria-label^="admin-msgraph-roles-remove-group"]')
    await remove.trigger('click')
    expect(removed).toEqual([['agent', 'Helpdesk Agents']])
  })

  it('locks the Admin card for someone who is not an owner', () => {
    const w = mountCards({ canGrantAdmin: false })
    const admin = w.get('[data-testid="role-card-admin"]')
    expect(admin.text()).toContain('admin-msgraph-roles-owner-only')
    expect(admin.findComponent(SearchableDropdown).exists()).toBe(false)
    expect(admin.get('button[aria-label^="admin-msgraph-roles-remove-group"]').attributes('disabled')).toBeDefined()
    // The Agent card still takes groups.
    expect(w.get('[data-testid="role-card-agent"]').findComponent(SearchableDropdown).exists()).toBe(true)
  })

  describe('preview', () => {
    it('summarises what the next sync would change', () => {
      const w = mountCards()
      const preview = w.get('[data-testid="role-preview"]').text()
      expect(preview).toContain('admin-msgraph-roles-preview-summary')
      expect(preview).toContain('admin-msgraph-roles-preview-resulting')
      expect(preview).toContain('admin-msgraph-roles-preview-owners')
      expect(preview).not.toContain('admin-msgraph-roles-preview-demote-warning')
    })

    it('warns when people would be moved to a lower role', () => {
      const w = mountCards({ preview: livePreview({ demoted: 2 }) })
      expect(w.get('[data-testid="role-preview"]').text()).toContain('admin-msgraph-roles-preview-demote-warning')
    })

    it('says so when no mapping is saved, and before the preview has loaded', () => {
      const off = mountCards({ rules: [], preview: { enabled: false } })
      expect(off.get('[data-testid="role-preview"]').text()).toContain('admin-msgraph-roles-preview-off')
      off.unmount()
      const loading = mountCards({ preview: null })
      expect(loading.get('[data-testid="role-preview"]').text()).toContain('admin-msgraph-roles-preview-loading')
    })

    it('says so when the directory has no users yet', () => {
      const w = mountCards({ preview: livePreview({ evaluated: 0, unchanged: 0, promoted: 0, skipped_owner: 0 }) })
      expect(w.get('[data-testid="role-preview"]').text()).toContain('admin-msgraph-roles-preview-nobody')
    })
  })
})
