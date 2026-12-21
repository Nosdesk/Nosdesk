<script setup lang="ts">
/**
 * Move an asset to another status, with a reason, an optional ticket and
 * the details the target needs (a repair record, a disposal record). The
 * statuses offered are the moves the server allows (`GET /assets/statuses`):
 * on loan only to restore an asset whose loan is still open, nothing back to
 * on order. A server without that endpoint gets every other status, as
 * before. Opened from the asset page's state header.
 *
 * Moving into a status a record type opens with (repair, unless an admin
 * pointed another type at it) offers to open a record of that type, ticked;
 * the workspace adds the built-in repair type the first time. Moving out
 * offers to complete the open record (of the type that status opens, or
 * opened by a move into it), with a picker when there are several. Save
 * waits until the types and open records have loaded, so a quick submit
 * can't skip either section.
 *
 * A move into repair also asks where the asset is going and what stands in
 * for it while it is away: another asset, or an item described in a line.
 * Neither is sent unless filled. A move back out offers to return the asset
 * to its usual place and to end the stand-in, both ticked.
 */
import { computed, ref, watch } from 'vue';
import { useFluent } from 'fluent-vue';
import { useQueryCache } from '@pinia/colada';
import { formatDate } from '@nosdesk/core/utils/dateUtils';
import { currencyName, readAmountInput, type AmountInputError } from '@nosdesk/core/utils/money';
import { CURRENCY_CODES } from '@nosdesk/core/constants/currencies';
import BaseDropdown from '@/components/common/BaseDropdown.vue';
import SearchableDropdown from '@/components/common/SearchableDropdown.vue';
import Button from '@/components/common/Button.vue';
import Checkbox from '@/components/common/Checkbox.vue';
import FormInput from '@/components/common/FormInput.vue';
import FormTextarea from '@/components/common/FormTextarea.vue';
import DatePicker from '@/components/common/DatePicker.vue';
import DynamicAttributeForm, { type Schema } from '@/components/assets/DynamicAttributeForm.vue';
import AssetDisposalFields, {
  disposalBody,
  emptyDisposal,
  type DisposalDraft,
} from '@/components/assets/AssetDisposalFields.vue';
import Modal from '@/components/Modal.vue';
import PlaceField from '@/components/places/picker/PlaceField.vue';
import { moveTarget, type SiteChoice } from '@/components/places/picker/pickerModel';
import { TEXT_ACTION } from '@/components/places/styles';
import { getPaginatedAssets } from '@/services/assetService';
import { assetPlaceKeys, assetPlaceService } from '@nosdesk/core/services/assetPlaceService';
import { assetStandinKeys } from '@nosdesk/core/services/assetStandinService';
import {
  assetLifecycleKeys,
  assetLifecycleService,
  type LifecycleTransitionBody,
  type StandinBody,
} from '@nosdesk/core/services/assetLifecycleService';
import { assetRecordKeys, assetRecordService } from '@nosdesk/core/services/assetRecordService';
import {
  assetStatusKeys,
  assetStatusService,
  manualTargets,
} from '@nosdesk/core/services/assetStatusService';
import { useWorkspaceQuery, useWorkspaceQueryCache } from '@/queries/workspaceQuery';
import { metaForAssetStatus } from '@/utils/assetStatusMeta';
import { extractErrorMessage } from '@/utils/errors';
import {
  type Asset,
  type AssetRecord,
  type AssetRecordCoreField,
  type AssetRecordCoreFieldMode,
  type AssetRecordOutcome,
  type AssetStatus,
} from '@nosdesk/core/types/asset';

const props = defineProps<{
  show: boolean;
  assetId: number;
  currentStatus: string;
  hasActiveLoan: boolean;
  /** The asset's kind, so a record type not offered for it isn't either. */
  assetKind?: string;
  /** The asset's name, for the place and stand-in rows. */
  assetName?: string;
}>();
const emit = defineEmits<{ (e: 'close'): void; (e: 'transitioned', toStatus: string): void }>();

const fluent = useFluent();
const t = (key: string, args?: Record<string, string | number>) => fluent.$t(key, args);
const queryCache = useQueryCache();
const workspaceCache = useWorkspaceQueryCache();

/** The record types a move opens or completes, archived ones too (an open
 *  record can have one), with the workspace currency for a cost. */
const recordTypesQuery = useWorkspaceQuery({
  key: [...assetRecordKeys.types, 'with-archived'],
  query: () => assetRecordService.types(true),
  enabled: () => props.show,
});
/** The moves the server allows; null from a server without the endpoint. */
const statusesQuery = useWorkspaceQuery({
  key: [...assetStatusKeys.root],
  query: () => assetStatusService.list(),
  enabled: () => props.show,
});
/** The built-ins, for a type the workspace hasn't added yet. */
const catalogueQuery = useWorkspaceQuery({
  key: [...assetRecordKeys.catalogue],
  query: () => assetRecordService.catalogue(),
  enabled: () => props.show,
});

/** What the dialog needs of a record type, whether the workspace has it or
 *  a move would add it from the catalogue. */
interface OpenableType {
  slug: string;
  label: string | null;
  field_schema: Record<string, unknown>;
  field_order: string[];
  core_fields: Partial<Record<AssetRecordCoreField, AssetRecordCoreFieldMode>>;
  outcomes: AssetRecordOutcome[];
  applies_to_kinds: string[] | null;
}

/** The live type a move into `status` opens a record of. Failing that, the
 *  catalogue entry the move would add, when the workspace never added it; one
 *  it added and archived, or pointed elsewhere, stays out. */
function typeOpenedBy(status: string): OpenableType | null {
  const live = (recordTypesQuery.data.value?.types ?? []).find(
    (type) => type.opens_with_status === status && !type.archived_at,
  );
  if (live) return live;
  const entry = (catalogueQuery.data.value ?? []).find(
    (e) => e.opens_with_status === status && !e.added,
  );
  return entry ? { ...entry, label: null, applies_to_kinds: null } : null;
}

function offeredForKind(type: OpenableType | null): OpenableType | null {
  if (!type) return null;
  if (type.applies_to_kinds && props.assetKind && !type.applies_to_kinds.includes(props.assetKind)) {
    return null;
  }
  return type;
}

/** The asset's open records a move out of its status completes: of the
 *  type that status opens, or opened by a move into it. */
const openRecordsQuery = useWorkspaceQuery({
  key: () => [...assetRecordKeys.forAsset(props.assetId), 'open', 'leaving', props.currentStatus],
  query: () =>
    assetRecordService.list(props.assetId, { open: true, leaving: props.currentStatus }),
  enabled: () => props.show,
});
const openRecords = computed<AssetRecord[]>(() => openRecordsQuery.data.value?.records ?? []);

/** Whether what the move may write, or where it may go, is still loading. */
const recordsLoading = computed(
  () =>
    statusesQuery.status.value === 'pending' ||
    recordTypesQuery.status.value === 'pending' ||
    catalogueQuery.status.value === 'pending' ||
    openRecordsQuery.status.value === 'pending',
);

const currency = computed(
  () => recordTypesQuery.data.value?.currency ?? recordTypesQuery.data.value?.suggested_currency ?? '',
);

function typeName(type: OpenableType): string {
  return type.label ?? t(`asset-record-type-${type.slug}`);
}

/** The built-in repair type under its own name gets the plain wording. */
function isPlainRepair(type: OpenableType): boolean {
  return type.slug === 'repair' && !type.label;
}

function shown(type: OpenableType, field: AssetRecordCoreField): boolean {
  return type.core_fields[field] !== 'hidden';
}

function required(type: OpenableType, field: AssetRecordCoreField): boolean {
  return type.core_fields[field] === 'required';
}

/** The type's fields in their order, each titled: a built-in field with no
 *  title of its own reads in the reader's language. */
function orderedSchema(type: OpenableType): Schema {
  const properties = (type.field_schema.properties ?? {}) as Record<string, Record<string, unknown>>;
  const keys = [
    ...type.field_order.filter((key) => key in properties),
    ...Object.keys(properties).filter((key) => !type.field_order.includes(key)),
  ];
  const ordered: NonNullable<Schema['properties']> = {};
  for (const key of keys) {
    const prop = properties[key] ?? {};
    ordered[key] = {
      ...prop,
      title: (prop.title as string | undefined) ?? t(`asset-record-field-${type.slug}-${key}`),
    };
  }
  return {
    type: 'object',
    properties: ordered,
    required: (type.field_schema.required as string[] | undefined) ?? [],
  };
}

function outcomeLabel(type: OpenableType, outcome: AssetRecordOutcome): string {
  return outcome.label ?? t(`asset-record-outcome-${type.slug}-${outcome.key}`);
}

/** Today in the browser's timezone, as the date picker writes days. */
function today(): string {
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

const submitting = ref(false);
const errorMessage = ref('');

const toStatus = ref<AssetStatus | ''>('');
const reason = ref('');
const ticketIdInput = ref('');
const repairVendor = ref('');
const repairRma = ref('');
const repairOffsite = ref(false);
const repairExpectedReturn = ref('');
const disposal = ref<DisposalDraft>(emptyDisposal());
const openRecord = ref(true);
const recordSummary = ref('');
const recordVendor = ref('');
const recordReference = ref('');
const recordAttributes = ref<Record<string, unknown>>({});
/** A record field holds an amount that doesn't read. */
const attributesInvalid = ref(false);
/** A save was tried while a record field's amount didn't read. */
const attributesTried = ref(false);
/** Counts each reset, so the record fields start over with it. */
const formRound = ref(0);
const completeRecord = ref(true);
const completeRecordId = ref<number | null>(null);
const completeOutcome = ref('');
const completeCost = ref('');
const completedOn = ref(today());
/** The day the picker started on. Left there, the record completes at the
 *  move itself: the browser's today can fall before the day the server
 *  dated the work, in the workspace's timezone. */
const completedOnDefault = ref(completedOn.value);

/** The type the chosen status opens, when the asset's kind is offered it. */
const enteringType = computed(() =>
  toStatus.value ? offeredForKind(typeOpenedBy(toStatus.value)) : null,
);
/** The open record the move out completes, picked or the only one. */
const completing = computed(() => {
  if (openRecords.value.length === 0) return null;
  if (openRecords.value.length === 1) return openRecords.value[0];
  return openRecords.value.find((r) => r.id === completeRecordId.value) ?? null;
});
/** The type of the record the move completes: the picked one's, else the
 *  first open one's until one is picked. */
const leavingType = computed<OpenableType | null>(() => {
  const record = completing.value ?? openRecords.value[0];
  if (!record) return null;
  return (recordTypesQuery.data.value?.types ?? []).find((t) => t.id === record.record_type_id) ?? null;
});
// Another record's type has other outcomes.
watch(completeRecordId, () => {
  completeOutcome.value = '';
});

/** The cost as typed, read in the reader's locale. */
const costInput = computed(() => {
  const text = completeCost.value.trim();
  return text ? readAmountInput(text) : null;
});
const COST_ERRORS: Record<AmountInputError, string> = {
  invalid: 'asset-lifecycle-record-cost-invalid',
  ambiguous: 'asset-lifecycle-record-cost-ambiguous',
  negative: 'asset-lifecycle-record-cost-negative',
  too_many_decimals: 'asset-lifecycle-record-cost-invalid',
};
// While the workspace has no currency, the cost names its own.
const pickedCurrency = ref('');
const costCurrency = computed(() => currency.value || pickedCurrency.value);
const currencyOptions = computed(() =>
  currency.value
    ? []
    : CURRENCY_CODES.map((code) => ({ value: code, label: currencyName(code), description: code })),
);
const costError = computed(() => {
  if (costInput.value && !costInput.value.ok) return t(COST_ERRORS[costInput.value.error]);
  if (costInput.value?.ok && !costCurrency.value) return t('money-currency-needed');
  return '';
});

const statusOptions = computed(() =>
  manualTargets(statusesQuery.data.value ?? null, props.currentStatus, props.hasActiveLoan),
);
// The targets arrive after the dialog opens: keep the pick one of them.
watch(statusOptions, (options) => {
  if (!toStatus.value || !options.includes(toStatus.value)) toStatus.value = options[0] ?? '';
});
const statusDropdownOptions = computed(() =>
  statusOptions.value.map((status) => ({
    value: status,
    label: t(metaForAssetStatus(status).labelKey),
  })),
);
const outcomeOptions = computed(() => {
  const type = leavingType.value;
  if (!type) return [];
  return [
    { value: '', label: t('asset-lifecycle-record-outcome-none') },
    ...type.outcomes.map((o) => ({ value: o.key, label: outcomeLabel(type, o) })),
  ];
});

function recordChoiceLabel(record: AssetRecord): string {
  // A bare day: read in UTC so it isn't shifted to the day before.
  const date = formatDate(record.occurred_on, 'date', 'UTC');
  const detail = record.reference ?? record.vendor ?? record.summary;
  return detail
    ? t('asset-lifecycle-record-choice', { date, detail })
    : t('asset-lifecycle-record-choice-plain', { date });
}

const recordChoiceOptions = computed(() =>
  openRecords.value.map((record) => ({ value: record.id, label: recordChoiceLabel(record) })),
);


// ---- Where it goes, and what stands in --------------------------------------

/** Where the asset is and usually lives, and its live stand-in. A server
 *  without places, or a reader who can't see them, leaves the rows out. */
const whereQuery = useWorkspaceQuery({
  key: () => assetPlaceKeys.forAsset(props.assetId),
  query: () => assetPlaceService.whereabouts(props.assetId).catch(() => null),
  enabled: () => props.show,
});
const whereabouts = computed(() => whereQuery.data.value ?? null);
const name = computed(() => props.assetName?.trim() || t('asset-standin-this-asset'));

const moveTo = ref<SiteChoice | null>(null);
const standinMode = ref<'asset' | 'described'>('asset');
const standinAsset = ref<Asset | null>(null);
const standinText = ref('');
const standinSearch = ref('');
const standinOptions = ref<Asset[]>([]);
const standinListOpen = ref(false);
const standinSetStatus = ref(true);
const standinCopyAssignment = ref(false);
const returnToUsual = ref(true);
const endStandin = ref(true);

/** A status that sends the asset away, so something may stand in. */
const goingAway = computed(() => toStatus.value === 'in_repair');
/** A status the asset is in use or in stock in: it comes back. */
const comingBack = computed(() => toStatus.value === 'in_service' || toStatus.value === 'in_stock');

/** The stand-in something is being for this asset, while one is live. */
const liveStandin = computed(() => {
  const s = whereabouts.value?.standin;
  return s && s.role === 'original' ? s : null;
});
/** Back to its usual place: offered when it is away from one. */
const offersReturn = computed(
  () => comingBack.value && !!whereabouts.value?.away && !!whereabouts.value.usual,
);
const offersEndStandin = computed(() => !!liveStandin.value && !!toStatus.value && !goingAway.value);
// Leaving for good (retired, disposed): the stand-in may be staying on as
// the replacement, so ending it is not assumed.
watch([comingBack, offersEndStandin], ([back]) => {
  endStandin.value = back;
});

/** Where the stand-in's own usual place is, to say where it goes back to. */
const standinHomeQuery = useWorkspaceQuery({
  key: () => assetPlaceKeys.forAsset(liveStandin.value?.standin?.id ?? 0),
  query: () => assetPlaceService.whereabouts(liveStandin.value!.standin!.id).catch(() => null),
  enabled: () => props.show && !!liveStandin.value?.standin,
});
const liveStandinName = computed(
  () => liveStandin.value?.standin?.name ?? liveStandin.value?.standin_label ?? t('asset-standin-something'),
);
const endStandinLabel = computed(() => {
  const s = liveStandin.value;
  if (!s) return '';
  // A described item has no place of its own to go back to.
  if (s.described) return t('asset-standin-return-end-described', { standin: liveStandinName.value });
  const home = standinHomeQuery.data.value?.usual?.label;
  return home
    ? t('asset-standin-return-end', { standin: liveStandinName.value, place: home })
    : t('asset-standin-return-end-came-from', { standin: liveStandinName.value });
});

let standinTimer: ReturnType<typeof setTimeout> | null = null;
async function loadStandinOptions() {
  try {
    // Spares first, as the loaner picker lists them: in stock, then in service.
    const res = await getPaginatedAssets(
      { page: 1, pageSize: 20, search: standinSearch.value.trim() || undefined, status: 'in_stock,in_service' },
      'standin-picker',
    );
    standinOptions.value = res.data
      .filter((a) => a.id !== props.assetId)
      .sort((a, b) => Number(b.status === 'in_stock') - Number(a.status === 'in_stock'));
  } catch (e) {
    if (e instanceof Error && e.message === 'REQUEST_CANCELLED') return;
    standinOptions.value = [];
  }
}
function openStandinList() {
  if (standinListOpen.value) return;
  standinListOpen.value = true;
  void loadStandinOptions();
}
watch(standinSearch, () => {
  if (!standinListOpen.value) return;
  if (standinTimer) clearTimeout(standinTimer);
  standinTimer = setTimeout(() => void loadStandinOptions(), 300);
});
function pickStandin(asset: Asset) {
  standinAsset.value = asset;
  standinListOpen.value = false;
  standinSearch.value = '';
  standinSetStatus.value = true;
}
function standinFacts(asset: Asset): string {
  return [asset.asset_tag, t(metaForAssetStatus(asset.status).labelKey)].filter(Boolean).join(' · ');
}

/** The stand-in to start, or nothing when the row is left empty. */
function buildStandin(): StandinBody | undefined {
  if (!goingAway.value) return undefined;
  if (standinMode.value === 'described') {
    const description = standinText.value.trim();
    return description ? { description } : undefined;
  }
  const asset = standinAsset.value;
  if (!asset) return undefined;
  const body: StandinBody = { asset_id: asset.id };
  // Ticked is the server's default; only an unticked box is said.
  if (asset.status === 'in_stock' && !standinSetStatus.value) body.set_status = false;
  if (standinCopyAssignment.value) body.copy_assignment = true;
  return body;
}

/** What the place and stand-in rows add to the move: nothing unless filled. */
function buildPlaces(): Partial<LifecycleTransitionBody> {
  const out: Partial<LifecycleTransitionBody> = {};
  const target = goingAway.value && moveTo.value ? moveTarget(moveTo.value) : null;
  if (target?.site_id != null) out.move_to = { site_id: target.site_id, location_id: target.location_id ?? null };
  const standin = buildStandin();
  if (standin) out.standin = standin;
  // Refused beside `move_to`, which only a move away sets.
  if (offersReturn.value && returnToUsual.value && !out.move_to) out.return_to_usual = true;
  if (offersEndStandin.value && endStandin.value) out.end_standin = {};
  return out;
}

function resetForm() {
  toStatus.value = statusOptions.value[0] ?? '';
  reason.value = '';
  ticketIdInput.value = '';
  repairVendor.value = '';
  repairRma.value = '';
  repairOffsite.value = false;
  repairExpectedReturn.value = '';
  disposal.value = emptyDisposal();
  openRecord.value = true;
  recordSummary.value = '';
  recordVendor.value = '';
  recordReference.value = '';
  recordAttributes.value = {};
  attributesInvalid.value = false;
  attributesTried.value = false;
  formRound.value++;
  completeRecord.value = true;
  completeRecordId.value = null;
  completeOutcome.value = '';
  completeCost.value = '';
  completedOn.value = today();
  completedOnDefault.value = completedOn.value;
  errorMessage.value = '';
  moveTo.value = null;
  standinMode.value = 'asset';
  standinAsset.value = null;
  standinText.value = '';
  standinSearch.value = '';
  standinOptions.value = [];
  standinListOpen.value = false;
  standinSetStatus.value = true;
  standinCopyAssignment.value = false;
  returnToUsual.value = true;
  endStandin.value = comingBack.value;
}

// A fresh form each time the dialog opens.
watch(
  () => props.show,
  (open) => {
    if (open) resetForm();
  },
  { immediate: true },
);

/** Whether the move opens a record: offered and ticked. */
const opensRecord = computed(() => !!enteringType.value && openRecord.value);
/** Whether the move completes a record: there is one open and it's ticked. */
const completesRecord = computed(
  () => !!leavingType.value && openRecords.value.length > 0 && completeRecord.value,
);

/** The old repair details, for a move into repair that opens no record
 *  because no type can (the workspace archived its repair type). */
const legacyRepair = computed(() => toStatus.value === 'in_repair' && !enteringType.value);

/** A value worth sending: not empty text and not an empty list. */
function filled(value: unknown): boolean {
  if (value === undefined || value === null) return false;
  if (typeof value === 'string') return value.trim() !== '';
  if (Array.isArray(value)) return value.length > 0;
  return true;
}

function buildRecord(): LifecycleTransitionBody['record'] {
  if (!opensRecord.value) return undefined;
  const attributes = Object.fromEntries(
    Object.entries(recordAttributes.value).filter(([, value]) => filled(value)),
  );
  return {
    summary: recordSummary.value.trim() || null,
    vendor: recordVendor.value.trim() || null,
    reference: recordReference.value.trim() || null,
    attributes,
  };
}

function buildCompletion(): LifecycleTransitionBody['complete_record'] {
  if (!completesRecord.value) return undefined;
  const cost = costInput.value;
  return {
    record_id: completing.value?.id ?? completeRecordId.value,
    outcome: completeOutcome.value || null,
    cost: cost?.ok ? { amount: cost.amount, currency: costCurrency.value || null } : null,
    completed_on:
      completedOn.value && completedOn.value !== completedOnDefault.value
        ? completedOn.value
        : null,
  };
}

function buildMetadata(): Record<string, unknown> {
  if (legacyRepair.value) {
    const meta: Record<string, unknown> = {};
    if (repairVendor.value.trim()) meta.vendor = repairVendor.value.trim();
    if (repairRma.value.trim()) meta.rma_number = repairRma.value.trim();
    if (repairOffsite.value) meta.offsite = true;
    if (repairExpectedReturn.value) meta.expected_return = repairExpectedReturn.value;
    return meta;
  }
  return {};
}

function buildDisposal() {
  if (toStatus.value !== 'disposed') return undefined;
  return disposalBody(disposal.value);
}

function parseTicketId(): number | null {
  const raw = ticketIdInput.value.trim();
  if (!raw) return null;
  const n = Number.parseInt(raw, 10);
  return Number.isFinite(n) && n > 0 ? n : null;
}

/** The completion can't go until a record is picked from several. */
const needsChoice = computed(
  () => completesRecord.value && openRecords.value.length > 1 && !completing.value,
);
/** Save waits for the record queries, a picked record and a readable cost. */
const blocked = computed(
  () =>
    recordsLoading.value || needsChoice.value || (completesRecord.value && !!costError.value),
);

async function submitTransition() {
  if (!toStatus.value || blocked.value) return;
  // Held here, not by a disabled button, so the field can say why.
  if (attributesInvalid.value) {
    attributesTried.value = true;
    return;
  }
  submitting.value = true;
  errorMessage.value = '';
  try {
    const newStatus = toStatus.value;
    const places = buildPlaces();
    await assetLifecycleService.transition(props.assetId, {
      to_status: newStatus,
      reason: reason.value.trim() || null,
      ticket_id: parseTicketId(),
      metadata: buildMetadata(),
      disposal: buildDisposal(),
      record: buildRecord(),
      complete_record: buildCompletion(),
      ...places,
    });
    await queryCache.invalidateQueries({ key: assetLifecycleKeys.forAsset(props.assetId) });
    await Promise.all([
      workspaceCache.invalidateQueries({ key: [...assetRecordKeys.forAsset(props.assetId)] }),
      // A first repair record adds the type to the workspace.
      workspaceCache.invalidateQueries({ key: [...assetRecordKeys.types] }),
      workspaceCache.invalidateQueries({ key: assetPlaceKeys.forAsset(props.assetId) }),
      ...(places.standin || places.end_standin
        ? [workspaceCache.invalidateQueries({ key: [...assetStandinKeys.root] })]
        : []),
    ]);
    emit('transitioned', newStatus);
  } catch (e) {
    // The server explains refusals (disposal is final, the asset is out on
    // loan, a missing disposal record), so show its message.
    errorMessage.value = extractErrorMessage(e, t('asset-lifecycle-transition-failed'));
  } finally {
    submitting.value = false;
  }
}

</script>

<template>
  <Modal
    :show="show"
    :title="$t('asset-lifecycle-modal-title')"
    size="md"
    @close="emit('close')"
  >
    <div class="flex flex-col gap-4">
      <BaseDropdown
        :model-value="toStatus"
        :options="statusDropdownOptions"
        :label="$t('asset-lifecycle-modal-to-status')"
        size="sm"
        @update:model-value="toStatus = String($event) as AssetStatus"
      />

      <FormTextarea
        v-model="reason"
        :label="$t('asset-lifecycle-modal-reason')"
        :placeholder="$t('asset-lifecycle-modal-reason-placeholder')"
        :rows="3"
      />

      <FormInput
        v-model="ticketIdInput"
        :label="$t('asset-lifecycle-modal-ticket')"
        :placeholder="$t('asset-lifecycle-modal-ticket-placeholder')"
        inputmode="numeric"
      />

      <section
        v-if="leavingType && openRecords.length > 0"
        class="flex flex-col gap-3 border-t border-default pt-4"
        data-testid="complete-record"
      >
        <Checkbox
          v-model="completeRecord"
          :label="isPlainRepair(leavingType)
            ? $t('asset-lifecycle-record-complete')
            : $t('asset-lifecycle-record-complete-type', { type: typeName(leavingType) })"
        />
        <template v-if="completeRecord">
          <BaseDropdown
            v-if="openRecords.length > 1"
            :model-value="completeRecordId ?? ''"
            :options="recordChoiceOptions"
            :label="$t('asset-lifecycle-record-which')"
            :placeholder="$t('asset-lifecycle-record-which-placeholder')"
            size="sm"
            @update:model-value="completeRecordId = Number($event)"
          />
          <BaseDropdown
            v-if="shown(leavingType, 'outcome')"
            :model-value="completeOutcome"
            :options="outcomeOptions"
            :label="$t('asset-lifecycle-record-outcome')"
            size="sm"
            @update:model-value="completeOutcome = String($event)"
          />
          <FormInput
            v-if="shown(leavingType, 'cost')"
            v-model="completeCost"
            :label="$t('asset-lifecycle-record-cost', { currency: costCurrency })"
            inputmode="decimal"
            :required="required(leavingType, 'cost')"
            :error="costError"
          />
          <SearchableDropdown
            v-if="shown(leavingType, 'cost') && !currency"
            :model-value="pickedCurrency"
            :options="currencyOptions"
            :label="$t('money-currency-pick')"
            :description="$t('money-currency-pick-hint')"
            size="sm"
            data-testid="complete-cost-currency"
            @update:model-value="pickedCurrency = String($event)"
          />
          <DatePicker
            v-model="completedOn"
            :label="$t('asset-lifecycle-record-completed-on')"
          />
        </template>
      </section>

      <section
        v-if="enteringType"
        class="flex flex-col gap-3 border-t border-default pt-4"
        data-testid="open-record"
      >
        <Checkbox
          v-model="openRecord"
          :label="isPlainRepair(enteringType)
            ? $t('asset-lifecycle-record-open')
            : $t('asset-lifecycle-record-open-type', { type: typeName(enteringType) })"
        />
        <template v-if="openRecord">
          <FormInput
            v-if="required(enteringType, 'summary')"
            v-model="recordSummary"
            :label="$t('asset-lifecycle-record-summary')"
            required
          />
          <FormInput
            v-if="shown(enteringType, 'vendor')"
            v-model="recordVendor"
            :label="$t('asset-lifecycle-record-vendor')"
            :required="required(enteringType, 'vendor')"
          />
          <FormInput
            v-if="shown(enteringType, 'reference')"
            v-model="recordReference"
            :label="$t('asset-lifecycle-record-reference')"
            :placeholder="$t('asset-lifecycle-record-reference-placeholder')"
            :required="required(enteringType, 'reference')"
          />
          <DynamicAttributeForm
            :key="formRound"
            v-model="recordAttributes"
            :schema="orderedSchema(enteringType)"
            :currency="recordTypesQuery.data.value ? currency || null : undefined"
            eager
            :show-errors="attributesTried"
            @update:invalid="(v: boolean) => (attributesInvalid = v)"
          />
        </template>
      </section>

      <!-- Going away: where to, and what stands in. Nothing happens unless
           filled. -->
      <section v-if="goingAway" class="flex flex-col gap-4 border-t border-default pt-4" data-testid="standin-start">
        <PlaceField
          v-model="moveTo"
          :label="$t('asset-standin-where-going')"
          :placeholder="$t('asset-standin-where-going-placeholder')"
          :near-site-id="whereabouts?.current?.site_id ?? null"
          :back-label="name"
          clearable
          :clear-label="$t('asset-standin-where-going-clear')"
        />

        <div class="flex flex-col gap-1.5">
          <h3 class="text-xs font-medium uppercase tracking-wide text-tertiary">{{ $t('asset-standin-while-away') }}</h3>

          <FormInput
            v-if="standinMode === 'described'"
            v-model="standinText"
            :aria-label="$t('asset-standin-describe-label')"
            :placeholder="$t('asset-standin-describe-placeholder')"
            maxlength="200"
            data-testid="standin-describe"
          />
          <div
            v-else-if="standinAsset"
            class="flex items-baseline justify-between gap-3 rounded-lg border border-field bg-surface-alt px-3 py-1.5 text-sm max-md:min-h-11 max-md:items-center max-md:text-base"
            data-testid="standin-chosen"
          >
            <span class="min-w-0 [overflow-wrap:anywhere]">
              <span class="text-primary">{{ standinAsset.name }}</span>
              <span v-if="standinFacts(standinAsset)" class="text-secondary"> · {{ standinFacts(standinAsset) }}</span>
            </span>
            <button type="button" class="shrink-0" :class="TEXT_ACTION" @click="standinAsset = null; openStandinList()">
              {{ $t('asset-standin-change') }}
            </button>
          </div>
          <template v-else>
            <FormInput
              v-model="standinSearch"
              type="search"
              :aria-label="$t('asset-standin-find')"
              :placeholder="$t('asset-standin-find')"
              autocomplete="off"
              data-testid="standin-find"
              @focus="openStandinList"
            />
            <ul
              v-if="standinListOpen"
              class="flex max-h-44 flex-col divide-y divide-default overflow-y-auto rounded-lg border border-default"
              :aria-label="$t('asset-standin-find')"
            >
              <li v-if="standinOptions.length === 0" class="px-3 py-2 text-sm text-secondary">{{ $t('asset-standin-none-found') }}</li>
              <li v-for="option in standinOptions" :key="option.id">
                <button
                  type="button"
                  class="flex w-full items-baseline justify-between gap-3 px-3 py-1.5 text-left text-sm hover:bg-surface-hover focus-visible:bg-surface-hover focus-visible:outline-none max-md:min-h-11 max-md:items-center max-md:text-base"
                  data-testid="standin-option"
                  @click="pickStandin(option)"
                >
                  <span class="min-w-0 text-primary [overflow-wrap:anywhere]">{{ option.name }}</span>
                  <span class="shrink-0 text-xs text-secondary max-md:text-sm">{{ standinFacts(option) }}</span>
                </button>
              </li>
            </ul>
          </template>

          <template v-if="standinMode === 'described' ? standinText.trim() : standinAsset">
            <p class="text-sm text-secondary" data-testid="standin-goes-to">
              {{ whereabouts?.current
                ? $t('asset-standin-goes-to', { place: whereabouts.current.label, asset: name })
                : $t('asset-standin-goes-nowhere', { asset: name }) }}
            </p>
            <p v-if="standinMode === 'described'" class="text-sm text-secondary">{{ $t('asset-standin-described-hint', { asset: name }) }}</p>
            <template v-else-if="standinAsset">
              <div v-if="standinAsset.status === 'in_stock'" class="flex items-center max-md:min-h-11">
                <Checkbox v-model="standinSetStatus" size="sm" :label="$t('asset-standin-set-status', { standin: standinAsset.name })" />
              </div>
              <div class="flex items-center max-md:min-h-11">
                <Checkbox v-model="standinCopyAssignment" size="sm" :label="$t('asset-standin-copy-assignment', { asset: name })" />
              </div>
            </template>
          </template>

          <button
            type="button"
            class="self-start text-sm max-md:min-h-11 max-md:text-base"
            :class="TEXT_ACTION"
            data-testid="standin-mode"
            @click="standinMode = standinMode === 'described' ? 'asset' : 'described'"
          >
            {{ standinMode === 'described' ? $t('asset-standin-choose-instead') : $t('asset-standin-describe-instead') }}
          </button>
        </div>
      </section>

      <!-- Coming back: to its usual place, and the stand-in home. -->
      <section
        v-if="offersReturn || offersEndStandin"
        class="flex flex-col gap-2 border-t border-default pt-4"
        data-testid="standin-return"
      >
        <div v-if="offersReturn" class="flex items-center max-md:min-h-11">
          <Checkbox
            v-model="returnToUsual"
            :label="$t('asset-standin-return-usual', { asset: name, place: whereabouts?.usual?.label ?? '' })"
          />
        </div>
        <div v-if="offersEndStandin" class="flex items-center max-md:min-h-11">
          <Checkbox v-model="endStandin" :label="endStandinLabel" />
        </div>
        <p v-if="offersEndStandin" class="text-xs text-secondary max-md:text-sm">
          {{ $t('asset-standin-return-hint', { standin: liveStandinName }) }}
        </p>
      </section>

      <template v-if="legacyRepair">
        <FormInput
          v-model="repairVendor"
          :label="$t('asset-lifecycle-meta-vendor')"
        />
        <FormInput
          v-model="repairRma"
          :label="$t('asset-lifecycle-meta-rma')"
        />
        <Checkbox
          v-model="repairOffsite"
          :label="$t('asset-lifecycle-meta-offsite')"
        />
        <DatePicker
          v-model="repairExpectedReturn"
          :label="$t('asset-lifecycle-meta-expected-return')"
        />
      </template>

      <AssetDisposalFields v-if="toStatus === 'disposed'" v-model="disposal" :enabled="show" />

      <p v-if="errorMessage" class="text-sm text-status-error">{{ errorMessage }}</p>
    </div>

    <template #footer>
      <div class="modal-actions">
        <Button variant="secondary" @click="emit('close')">
          {{ $t('asset-lifecycle-modal-cancel') }}
        </Button>
        <Button
          :loading="submitting"
          :disabled="!toStatus || blocked"
          @click="submitTransition"
        >
          {{ $t('asset-lifecycle-modal-submit') }}
        </Button>
      </div>
    </template>
  </Modal>
</template>
