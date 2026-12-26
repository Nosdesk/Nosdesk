<script setup lang="ts">
/** A user's addresses (vCard ADR): typed, multi-valued, structured. Directory-
 *  synced rows (source set) are read-only. Mirrors UserEmailsCard.
 *
 *  For staff, while the workspace draws maps, an address that has been
 *  placed shows where it is: a 16:9 map under its row, the full width of
 *  the row (02-experience.md 5.5). The primary address's map is open; the
 *  others say "Show map", so a profile isn't a wall of maps. An approximate
 *  pin says so with its reason, and staff can move any pin, a synced row's
 *  too: the directory owns the address text, not where it is on the map.
 *  An address the geocoder couldn't place offers "Drop a pin".
 *
 *  Anyone else, and everyone while the map is off, sees the rows as text:
 *  no map mounts and no tile is asked for. A person's address is personal
 *  location, so its pin comes over REST with the row and is drawn here
 *  only. The plugin slot under each row stays. */
import { ref, computed, watch } from 'vue';
import { useFluent } from 'fluent-vue';
import SectionCard from '@/components/common/SectionCard.vue';
import ConfirmModal from '@/components/common/ConfirmModal.vue';
import Button from '@/components/common/Button.vue';
import FormInput from '@/components/common/FormInput.vue';
import Checkbox from '@/components/common/Checkbox.vue';
import BaseDropdown, { type DropdownOption } from '@/components/common/BaseDropdown.vue';
import Icon from '@/components/common/Icon.vue';
import ContactBadges from '@/components/settings/ContactBadges.vue';
import PluginSlot from '@/plugins/components/PluginSlot.vue';
import LocationMap from '@/components/location/LocationMap.vue';
import type { MapPin } from '@/components/location/types';
import MovePinModal from '@/components/places/MovePinModal.vue';
import { approximateWordsOf, isApproximate, mapsHrefOf, type PlacedPoint } from '@/components/places/placeBrief';
import { pinOf, type Translate } from '@/components/places/placesModel';
import { TEXT_ACTION } from '@/components/places/styles';
import { useContactList } from '@/composables/useContactList';
import { usePlacesMap } from '@/composables/usePlacesMap';
import { openExternalUrl } from '@/platform';
import { useAuthStore } from '@/stores/auth';
import { extractErrorMessage } from '@/utils/errors';
import type { LatLon } from '@nosdesk/core/utils/mapTiles';
import {
  listUserAddresses,
  addUserAddress,
  updateUserAddress,
  deleteUserAddress,
  setUserAddressPin,
  clearUserAddressPin,
  type UserAddress,
  type UserAddressInput,
} from '@nosdesk/core/services/userContactService';

const props = defineProps<{ uuid: string; editable: boolean }>();

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);

const { items: addresses, showAddForm, saving, pendingDelete, load, add, setPrimary, doDelete } =
  useContactList<UserAddress, UserAddressInput>({
    uuid: () => props.uuid,
    api: {
      list: listUserAddresses,
      add: addUserAddress,
      update: updateUserAddress,
      remove: deleteUserAddress,
    },
    errorKeys: {
      load: 'user-addresses-error-load',
      save: 'user-addresses-error-save',
      delete: 'user-addresses-error-delete',
    },
    toInput: (a) => ({
      address_type: a.address_type,
      street: a.street,
      city: a.city,
      region: a.region,
      postal_code: a.postal_code,
      country: a.country,
      label: a.label,
    }),
  });
watch(() => props.uuid, load, { immediate: true });

const TYPES = ['work', 'home', 'other'];
const typeOptions = computed<DropdownOption[]>(() =>
  TYPES.map((ty) => ({ value: ty, label: t(`user-addresses-type-${ty}`) })),
);

function blankDraft() {
  return {
    address_type: 'work',
    is_primary: false,
    street: '',
    city: '',
    region: '',
    postal_code: '',
    country: '',
  };
}
const draft = ref(blankDraft());

function cancel(): void {
  draft.value = blankDraft();
  showAddForm.value = false;
}

const draftEmpty = computed(
  () =>
    !draft.value.street.trim() &&
    !draft.value.city.trim() &&
    !draft.value.region.trim() &&
    !draft.value.postal_code.trim() &&
    !draft.value.country.trim(),
);

async function submit(): Promise<void> {
  if (draftEmpty.value) return;
  const ok = await add({ ...draft.value });
  if (ok) draft.value = blankDraft();
}

function formatAddress(a: UserAddress): string {
  return [a.street, a.city, a.region, a.postal_code, a.country].filter(Boolean).join(', ');
}

// ---- Where each address is ---------------------------------------------------

const auth = useAuthStore();
const { mapOn, tileSource } = usePlacesMap();
/** Staff only: a requester's browser never reaches the tile host (A9). */
const staff = computed(() => auth.isTechnician);
const showsMaps = computed(() => staff.value && mapOn.value && tileSource.value !== null);

interface Where {
  /** The pin to draw, when the address has been placed. */
  pin: MapPin | null;
  /** "Approximate", always with its reason. */
  reason: string | null;
  /** The geocoder tried and couldn't place the text. */
  notFound: boolean;
  /** Opens the maps app: coordinates for an exact pin, else the text. */
  maps: string | null;
  /** A lone exact pin opens one level short of the closest, where the
   *  street names still read; an approximate one fits what it stands for. */
  zoom: number | null;
  /** Set by hand, so it can be taken off again. */
  manual: boolean;
}

function pointOf(a: UserAddress): PlacedPoint {
  const pin = a.pin?.status === 'placed' ? a.pin : null;
  return {
    latitude: pin?.latitude ?? null,
    longitude: pin?.longitude ?? null,
    precision: pin?.precision ?? null,
    place_confirmed: pin?.place_confirmed ?? null,
  };
}

const whereById = computed(() => {
  const map = new Map<number, Where>();
  if (!staff.value) return map;
  for (const a of addresses.value) {
    const line = formatAddress(a);
    const point = pointOf(a);
    // With the map off the server sends no pin: the link carries the text.
    const pin = showsMaps.value ? pinOf(`address:${a.id}`, line, point, line, a.city) : null;
    map.set(a.id, {
      pin,
      reason: pin ? approximateWordsOf(point, a.city, t as Translate) : null,
      notFound: showsMaps.value && a.pin?.status === 'not_found',
      maps: line ? mapsHrefOf(point, line) : null,
      zoom: pin && !isApproximate(point) ? 15 : null,
      manual: point.precision === 'manual',
    });
  }
  return map;
});

/** The maps a person opened or closed by hand. Until they do, the primary
 *  address's map is open and the others are closed; one address alone is
 *  open either way. */
const mapChoice = ref(new Map<number, boolean>());
function mapOpen(a: UserAddress): boolean {
  return mapChoice.value.get(a.id) ?? (a.is_primary || addresses.value.length === 1);
}
function toggleMap(a: UserAddress): void {
  const next = new Map(mapChoice.value);
  next.set(a.id, !mapOpen(a));
  mapChoice.value = next;
}

function openMaps(href: string): void {
  void openExternalUrl(href);
}

// ---- Moving a pin -----------------------------------------------------------

const pinFor = ref<UserAddress | null>(null);
const pinSaving = ref(false);
const pinError = ref<string | null>(null);
const pinStart = computed<LatLon | null>(() => {
  const a = pinFor.value;
  if (!a) return null;
  const own = whereById.value.get(a.id)?.pin;
  if (own) return { lat: own.lat, lon: own.lon };
  // Nowhere yet: start from another of the person's addresses, if one is placed.
  for (const other of addresses.value) {
    const pin = whereById.value.get(other.id)?.pin;
    if (pin) return { lat: pin.lat, lon: pin.lon };
  }
  return null;
});
const pinZoom = computed(() => {
  const a = pinFor.value;
  if (a && whereById.value.get(a.id)?.pin) return 16;
  return pinStart.value ? 11 : 3;
});

function openPin(a: UserAddress): void {
  pinError.value = null;
  pinFor.value = a;
}

/** Put the row the server answers with in place of the one shown. */
function replaceAddress(row: UserAddress): void {
  addresses.value = addresses.value.map((a) => (a.id === row.id ? row : a));
}

async function writePin(run: (a: UserAddress) => Promise<UserAddress>): Promise<void> {
  const a = pinFor.value;
  if (!a || pinSaving.value) return;
  pinSaving.value = true;
  pinError.value = null;
  try {
    replaceAddress(await run(a));
    // A pin just set is worth seeing.
    mapChoice.value = new Map(mapChoice.value).set(a.id, true);
    pinFor.value = null;
  } catch (e) {
    pinError.value = extractErrorMessage(e, t('user-addresses-pin-failed'));
  } finally {
    pinSaving.value = false;
  }
}
const savePin = (point: LatLon) => writePin((a) => setUserAddressPin(props.uuid, a.id, point.lat, point.lon));
const removePin = () => writePin((a) => clearUserAddressPin(props.uuid, a.id));
</script>

<template>
  <SectionCard content-padding="p-4">
    <template #title>{{ t('user-addresses-title') }}</template>
    <template #headerActions>
      <Button v-if="editable && !showAddForm" size="sm" icon="add" @click="showAddForm = true">
        {{ t('user-addresses-add') }}
      </Button>
    </template>

    <div
      v-if="showAddForm && editable"
      class="mb-3 rounded-lg border border-default p-4 flex flex-col gap-3"
    >
      <div class="flex items-center gap-3">
        <BaseDropdown v-model="draft.address_type" :options="typeOptions" class="shrink-0" />
        <Checkbox v-model="draft.is_primary" :label="t('user-addresses-primary')" />
      </div>
      <FormInput v-model="draft.street" :label="t('user-addresses-field-street')" size="sm" />
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <FormInput v-model="draft.city" :label="t('user-addresses-field-city')" size="sm" />
        <FormInput v-model="draft.region" :label="t('user-addresses-field-region')" size="sm" />
        <FormInput v-model="draft.postal_code" :label="t('user-addresses-field-postal')" size="sm" />
        <FormInput v-model="draft.country" :label="t('user-addresses-field-country')" size="sm" />
      </div>
      <div class="flex justify-end gap-2 pt-1">
        <Button variant="secondary" size="sm" @click="cancel">{{ t('common-cancel') }}</Button>
        <Button size="sm" :loading="saving" :disabled="draftEmpty" @click="submit">
          {{ t('user-addresses-add') }}
        </Button>
      </div>
    </div>

    <p v-if="addresses.length === 0" class="text-sm text-tertiary py-2">{{ t('user-addresses-empty') }}</p>

    <div v-else class="flex flex-col gap-3">
      <div
        v-for="a in addresses"
        :key="a.id"
        class="bg-surface-alt rounded-lg border border-subtle overflow-hidden"
      >
        <!-- The row's buttons drop under the address where the two don't
             fit side by side, so a phone never squeezes it to a word a line. -->
        <div class="flex flex-wrap items-start gap-3 p-3">
          <Icon name="mapPin" size="md" class="text-secondary shrink-0 mt-0.5" />
          <div class="min-w-48 flex-1">
            <div class="flex items-center gap-2 flex-wrap">
              <span class="text-xs font-medium text-tertiary uppercase tracking-wide">
                {{ t(`user-addresses-type-${a.address_type}`) }}
              </span>
              <ContactBadges
                :primary="a.is_primary"
                :primary-label="t('user-addresses-primary')"
                :synced="!!a.source"
              />
            </div>
            <span class="text-sm text-primary">{{ formatAddress(a) || '—' }}</span>
            <!-- How sure the pin is, with its reason, or that there is none. -->
            <p
              v-if="whereById.get(a.id)?.reason"
              class="text-xs text-secondary"
              data-testid="address-approximate"
            >{{ whereById.get(a.id)?.reason }}</p>
            <p v-else-if="whereById.get(a.id)?.notFound" class="text-xs text-secondary" data-testid="address-not-placed">
              {{ t('user-addresses-not-placed') }}
            </p>
          </div>
          <div v-if="editable && !a.source" class="ml-auto flex items-center gap-2 shrink-0">
            <Button v-if="!a.is_primary" variant="secondary" size="sm" @click="setPrimary(a)">
              {{ t('user-addresses-set-primary') }}
            </Button>
            <Button
              variant="ghost-danger"
              size="sm"
              :aria-label="t('common-delete')"
              @click="pendingDelete = a"
            >
              {{ t('common-delete') }}
            </Button>
          </div>
        </div>
        <!-- Where it is: 16:9, one pin, the row's full width, and no
             gestures, so the page scrolls over it. Mounted only for staff
             while the workspace draws maps, and only while open. -->
        <div
          v-if="showsMaps && whereById.get(a.id)?.pin && mapOpen(a)"
          class="aspect-video max-h-72 w-full border-t border-subtle"
          data-testid="address-map"
        >
          <LocationMap
            :pins="[whereById.get(a.id)!.pin!]"
            :interactive="false"
            :tile-source="tileSource"
            :fallback-foot="false"
            :approximate-chip="false"
            :zoom="whereById.get(a.id)!.zoom"
            :label="t('places-map-of', { name: formatAddress(a) })"
          />
        </div>
        <!-- What staff can do about where it is. One line, in words. -->
        <div
          v-if="staff && (whereById.get(a.id)?.maps || showsMaps)"
          class="flex flex-wrap items-center gap-x-5 gap-y-1 border-t border-subtle px-3 py-2 text-sm"
          data-testid="address-actions"
        >
          <button
            v-if="showsMaps && formatAddress(a)"
            type="button"
            :class="TEXT_ACTION"
            data-testid="address-move-pin"
            @click="openPin(a)"
          >
            {{ whereById.get(a.id)?.pin ? t('places-move-pin') : whereById.get(a.id)?.notFound ? t('user-addresses-drop-pin') : t('places-set-pin') }}
          </button>
          <a
            v-if="whereById.get(a.id)?.maps"
            :href="whereById.get(a.id)!.maps!"
            :class="TEXT_ACTION"
            target="_blank"
            rel="noopener noreferrer"
            data-testid="address-open-maps"
            @click.prevent="openMaps(whereById.get(a.id)!.maps!)"
          >
            {{ t('location-map-open-in-maps') }}
          </a>
          <button
            v-if="showsMaps && whereById.get(a.id)?.pin && addresses.length > 1"
            type="button"
            class="ml-auto"
            :class="TEXT_ACTION"
            :aria-expanded="mapOpen(a)"
            data-testid="address-toggle-map"
            @click="toggleMap(a)"
          >
            {{ mapOpen(a) ? t('user-addresses-hide-map') : t('user-addresses-show-map') }}
          </button>
        </div>
        <!-- Per-address plugin enrichment (e.g. the Locations plugin's map).
             Renders nothing when no plugin targets user.address.panel. -->
        <PluginSlot target="user.address.panel" :context="{ address: a }" />
      </div>
    </div>

    <ConfirmModal
      :show="pendingDelete !== null"
      variant="danger"
      :title="t('user-addresses-confirm-title')"
      :message="t('user-addresses-confirm-message')"
      :confirm-label="t('common-delete')"
      @confirm="doDelete"
      @close="pendingDelete = null"
    />
    <MovePinModal
      v-if="showsMaps && tileSource && pinFor"
      :show="pinFor !== null"
      :name="formatAddress(pinFor)"
      :tile-source="tileSource"
      :start="pinStart"
      :zoom="pinZoom"
      :removable="whereById.get(pinFor.id)?.manual"
      :saving="pinSaving"
      :error="pinError"
      @close="pinFor = null"
      @save="savePin"
      @remove="removePin"
    />
  </SectionCard>
</template>
