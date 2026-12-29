import { describe, it, expect } from 'vitest'
import { adminNavGroups, adminNavItemHref, filterAdminNavGroups, filterAdminNavGroupsForRole } from './adminNavData'
import { SETTINGS_ENTRIES, SETTINGS_GROUPS, settingsEntriesForRoute } from './settingsRegistry'

describe('the settings registry', () => {
  it('has eight groups, each holding at least one entry', () => {
    expect(SETTINGS_GROUPS.map((g) => g.key)).toEqual([
      'workspace',
      'people',
      'tickets',
      'email',
      'portal',
      'assets',
      'data',
      'account',
    ])
    for (const group of SETTINGS_GROUPS) {
      expect(SETTINGS_ENTRIES.some((e) => e.group === group.key), group.key).toBe(true)
    }
  })

  it('names each page once', () => {
    const routes = SETTINGS_ENTRIES.flatMap((e) => (e.route ? [e.route] : []))
    expect(new Set(routes).size).toBe(routes.length)
    const titles = SETTINGS_ENTRIES.map((e) => e.titleKey)
    expect(new Set(titles).size).toBe(titles.length)
  })

  it('gives every entry a page in the app or on the Nosdesk account, not both', () => {
    for (const entry of SETTINGS_ENTRIES) {
      expect(Boolean(entry.route) !== Boolean(entry.controlPlanePath), entry.titleKey).toBe(true)
      // A page on the account is the account's.
      if (entry.controlPlanePath) expect(entry.owner, entry.titleKey).toBe('account')
    }
  })

  it('puts Setup first, in Workspace, then Regional settings', () => {
    expect(adminNavGroups[0].items.slice(0, 2).map((i) => i.route)).toEqual(['/admin/setup', '/admin/regional'])
  })

  it('finds the one entry a sub-page belongs to', () => {
    expect(settingsEntriesForRoute('/admin/rules/conflicts').map((e) => e.route)).toEqual(['/admin/rules'])
    expect(settingsEntriesForRoute('/admin/email').map((e) => e.route)).toEqual(['/admin/email'])
    expect(settingsEntriesForRoute('/admin/nothing')).toEqual([])
  })

  it('feeds the nav groups in registry order', () => {
    expect(adminNavGroups.map((g) => g.key)).toEqual(SETTINGS_GROUPS.map((g) => g.key))
    expect(adminNavGroups.flatMap((g) => g.items)).toEqual(
      SETTINGS_GROUPS.flatMap((g) => SETTINGS_ENTRIES.filter((e) => e.group === g.key)),
    )
  })
})

describe('the last group', () => {
  const labels = (isHosted: boolean) =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: true,
      isHosted,
      isOwner: true,
      controlPlaneUrl: 'https://manage.example.com',
    }).map((g) => g.labelKey)

  it('is Server on self-hosted and Nosdesk account on Cloud', () => {
    expect(labels(false).at(-1)).toBe('settings-group-server')
    expect(labels(true).at(-1)).toBe('settings-group-account')
  })
})

describe('deployment-only entries', () => {
  const opts = { isAdmin: true, isAuditReviewer: false, isPlatformAdmin: true };
  const routes = (isHosted: boolean) =>
    filterAdminNavGroupsForRole(adminNavGroups, { ...opts, isHosted })
      .flatMap(g => g.items.map(i => i.route));

  it('shows the license page to a self-hosted platform admin', () => {
    expect(routes(false)).toContain('/admin/license');
  });

  it('hides it on hosted, where Nosdesk licenses the instance', () => {
    expect(routes(true)).not.toContain('/admin/license');
    expect(routes(true)).toContain('/admin/workspaces');
  });
});

describe('the LDAP nav item', () => {
  const ldap = (isHosted: boolean) =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: false,
      isHosted,
    }).flatMap(g => g.items).find(i => i.route === '/admin/ldap')

  it('is left out on Cloud, which has no LDAP directory sync', () => {
    expect(ldap(true)).toBeUndefined()
  })

  it('keeps its own description on self-hosted', () => {
    expect(ldap(false)?.descriptionKey).toBe('admin-nav-ldap-description')
  })
});

describe('a workspace admin', () => {
  // An owner or admin of one workspace, with no platform role.
  const routes = (isHosted: boolean) =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: false,
      isHosted,
    }).flatMap(g => g.items.map(i => i.route));

  it('is not offered the cross-workspace console', () => {
    expect(routes(true)).not.toContain('/admin/workspaces');
  });

  it('is offered none of the platform pages, and every workspace page', () => {
    for (const isHosted of [true, false]) {
      const offered = routes(isHosted)
      const platform = SETTINGS_ENTRIES.filter((e) => e.tier === 'platform').map((e) => e.route)
      expect(offered.filter((r) => platform.includes(r))).toEqual([])
      expect(offered).toContain('/admin/regional')
    }
  });

  it('on self-hosted sees no Server group at all', () => {
    const groups = filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: false,
      isHosted: false,
    })
    expect(groups.map((g) => g.key)).not.toContain('account')
  });
});

describe('an audit reviewer', () => {
  it('sees only the audit log', () => {
    const routes = filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: false,
      isAuditReviewer: true,
      isPlatformAdmin: false,
      isHosted: true,
    }).flatMap(g => g.items.map(i => i.route))
    expect(routes).toEqual(['/admin/audit'])
  })
})

describe('Plan and billing', () => {
  const cp = 'https://manage.example.com'
  const titles = (opts: { isHosted: boolean; isOwner: boolean; isPlatformAdmin?: boolean; controlPlaneUrl?: string }) =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: opts.isPlatformAdmin ?? false,
      isHosted: opts.isHosted,
      isOwner: opts.isOwner,
      controlPlaneUrl: opts.controlPlaneUrl,
    }).flatMap(g => g.items)

  it('is offered to a Cloud owner, linking to the account dashboard', () => {
    const item = titles({ isHosted: true, isOwner: true, controlPlaneUrl: cp })
      .find(i => i.titleKey === 'admin-nav-plan-billing-title')
    expect(item).toBeTruthy()
    expect(adminNavItemHref(item!, `${cp}/`)).toBe(`${cp}/account/billing`)
    // Searchable by what a trialist types.
    const found = filterAdminNavGroups([{ key: 'account', labelKey: 'g', items: [item!] }], 'cancel', (k) => k)
    expect(found).toHaveLength(1)
  })

  it('is not offered to a Cloud admin who is not the owner', () => {
    const keys = titles({ isHosted: true, isOwner: false, isPlatformAdmin: true, controlPlaneUrl: cp }).map(i => i.titleKey)
    expect(keys).not.toContain('admin-nav-plan-billing-title')
  })

  it('is not offered on self-hosted, which keeps License', () => {
    const keys = titles({ isHosted: false, isOwner: true, isPlatformAdmin: true, controlPlaneUrl: cp }).map(i => i.titleKey)
    expect(keys).not.toContain('admin-nav-plan-billing-title')
    expect(keys).toContain('admin-nav-license-title')
  })

  it('is not offered while the account dashboard address is unknown', () => {
    const keys = titles({ isHosted: true, isOwner: true }).map(i => i.titleKey)
    expect(keys).not.toContain('admin-nav-plan-billing-title')
  })
})

describe('search', () => {
  it('finds Regional settings by what an admin types', () => {
    for (const q of ['time zone', 'currency', 'country']) {
      const found = filterAdminNavGroups(adminNavGroups, q, (k) => k).flatMap((g) => g.items.map((i) => i.route))
      expect(found, q).toContain('/admin/regional')
    }
  })
})

describe('Staff seats', () => {
  const cp = 'https://manage.example.test'
  const groupsFor = (opts: { isHosted?: boolean; isOwner?: boolean; controlPlaneUrl?: string }) =>
    filterAdminNavGroupsForRole(adminNavGroups, {
      isAdmin: true,
      isAuditReviewer: false,
      isPlatformAdmin: false,
      isHosted: opts.isHosted,
      isOwner: opts.isOwner,
      controlPlaneUrl: opts.controlPlaneUrl,
    })

  it('is offered to every Cloud admin under Nosdesk account, linking to the workspace seats', () => {
    const account = groupsFor({ isHosted: true, isOwner: false, controlPlaneUrl: cp }).find(g => g.key === 'account')
    expect(account?.labelKey).toBe('settings-group-account')
    const item = account?.items.find(i => i.titleKey === 'admin-nav-staff-seats-title')
    expect(item).toBeTruthy()
    expect(adminNavItemHref(item!, cp, 'acme co')).toBe(`${cp}/workspaces?workspace=acme%20co`)
  })

  it('is not offered on self-hosted or while the account dashboard address is unknown', () => {
    for (const opts of [{ isHosted: false, controlPlaneUrl: cp }, { isHosted: true }]) {
      const keys = groupsFor(opts).flatMap(g => g.items).map(i => i.titleKey)
      expect(keys).not.toContain('admin-nav-staff-seats-title')
    }
  })
})
