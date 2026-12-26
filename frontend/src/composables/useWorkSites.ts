/**
 * Where people work (location 1.2), read from the sync pool. Staff get each
 * person's `work_site_id` and `work_location_id` on their row, and the
 * sites and locations are in the pool too, so a person's page and the
 * people list name the place with no request of their own.
 */
import { computed, type ComputedRef } from 'vue'
import { useAggregate } from '@nosdesk/core/sync/composables'
import { usePeople } from '@nosdesk/core/sync/people'
import type { SiteLocationRow, SiteRow } from '@nosdesk/core/types/places'
import { siteChoice, type SiteChoice } from '@/components/places/picker/pickerModel'

/** The part of a person's pool row that says where they work. */
export interface WorkSiteFields {
  uuid: string
  work_site_id?: number | null
  work_location_id?: number | null
}

/** Where someone works, as the place field holds it, and whether the site
 *  has since been archived (it stays theirs; the card's suggestion skips it). */
export interface WorkPlace {
  choice: SiteChoice
  archived: boolean
}

export interface UseWorkSites {
  /** The workspace has a live site that isn't a home: there is somewhere to choose. */
  hasSites: ComputedRef<boolean>
  /** Where the person on `row` works, or null for nowhere, or a site the
   *  pool doesn't hold. */
  placeOf: (row: WorkSiteFields | null | undefined) => WorkPlace | null
  /** [`placeOf`] by the person's uuid, for a list of people. */
  placeOfPerson: (uuid: string) => WorkPlace | null
}

export function useWorkSites(): UseWorkSites {
  const sites = useAggregate<SiteRow>('site')
  const locations = useAggregate<SiteLocationRow>('site_location')
  const people = usePeople()

  const siteById = computed(() => new Map(sites.value.map((s) => [s.id, s])))
  const personById = computed(() => new Map(people.value.map((p) => [p.uuid, p])))
  const hasSites = computed(() => sites.value.some((s) => !s.archived_at && !s.residential))

  function placeOf(row: WorkSiteFields | null | undefined): WorkPlace | null {
    const siteId = row?.work_site_id
    if (siteId == null) return null
    const site = siteById.value.get(siteId)
    if (!site) return null
    // A location the pool no longer holds leaves the site.
    const locationId = locations.value.some((l) => l.id === row?.work_location_id && l.site_id === site.id)
      ? (row?.work_location_id ?? null)
      : null
    return { choice: siteChoice(site, locationId, locations.value), archived: !!site.archived_at }
  }

  return {
    hasSites,
    placeOf,
    placeOfPerson: (uuid) => placeOf(personById.value.get(uuid)),
  }
}
