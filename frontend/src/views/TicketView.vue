<script setup lang="ts">
/// <reference types="node" />
import { isErased } from '@nosdesk/core/utils/personName';
import LinkButton from '@/components/common/LinkButton.vue'
import Button from '@/components/common/Button.vue'
import { computed, onMounted, onUnmounted, watch, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useFluent } from "fluent-vue";
import { useAuthStore } from "@/stores/auth";
import { provideCurrentTicketId } from '@/composables/currentTicket';
import { useWorkspaceCapabilities } from "@/composables/useWorkspaceCapabilities";
import { PRIORITY_OPTIONS } from "@nosdesk/core/constants/ticketOptions";
import { categoryService } from "@nosdesk/core/services/categoryService";
import type { TicketCategory } from "@nosdesk/core/types/category";
import type { Ticket } from "@nosdesk/core/types/ticket";

// Composables
import { useTicketDetail } from "@/sync/stores/ticketDetail";
import { useGroupSubscription } from "@/sync/useGroupSubscription";
import { useTicketPresence } from "@/composables/useTicketPresence";
import { useSSE } from "@/services/sseService";
import { previewTicketField } from "@nosdesk/core/services/ticketService";
import { usePageTitle, type TitleableTicket } from "@/composables/usePageTitle";
import { useTicketDrag, shouldSuppressTicketDrop } from "@/composables/useTicketDrag";
import { parseTicketUrl } from "@/components/editor/ticketLinkPlugin";

// Components
import PresenceStack from "@/components/PresenceStack.vue";
import PullToRefresh from "@/components/common/PullToRefresh.vue";
import CollaborativeTicketArticle from "@/components/ticketComponents/CollaborativeTicketArticle.vue";
import TicketDetails from "@/components/ticketComponents/TicketDetails.vue";
import TicketActivity from "@/components/ticketComponents/TicketActivity.vue";
import DeviceSelectionModal from "@/components/ticketComponents/AssetSelectionModal.vue";
import CommentsAndAttachments from "@/components/ticketComponents/CommentsAndAttachments.vue";
import MergedIntoBanner from "@/components/ticketComponents/MergedIntoBanner.vue";
import SpamBanner from "@/components/ticketComponents/SpamBanner.vue";
import TriageBanner from "@/components/ticketComponents/TriageBanner.vue";
import MergedInField from "@/components/ticketComponents/MergedInField.vue";
import TicketPickerModal from "@/components/ticketComponents/TicketPickerModal.vue";
import ProjectSelectionModal from "@/components/ticketComponents/ProjectSelectionModal.vue";
import TicketGapFlag from "@/components/ticketComponents/TicketGapFlag.vue";
import TicketLoansCard from "@/components/ticketComponents/TicketLoansCard.vue";
import TicketPlaceCard from "@/components/ticketComponents/TicketPlaceCard.vue";
import { useWorkspaceFeatures } from "@/composables/useWorkspaceFeatures";
import { useMobileDetection } from "@/composables/useMobileDetection";
import documentationService from "@nosdesk/core/services/documentationService";
import { docUrl } from "@nosdesk/core/utils/docUrl";
import { pageTicketLinkKeys } from "@/composables/usePageTicketLinks";
import { useFlagTicketMutation } from "@/composables/useKnowledgeGaps";
import { useToastStore } from "@nosdesk/core/stores/toast";
import { useQuery, useQueryCache } from "@pinia/colada";
import rulesService from "@nosdesk/core/services/rulesService";
import type { TemplateVars } from "@nosdesk/core/services/cannedResponsesService";
import { useBrandingStore } from "@/stores/branding";
import BackButton from "@/components/common/BackButton.vue";
import PageTitleSlot from "@/components/PageTitleSlot.vue";
import ResponsiveMenu from "@/components/common/ResponsiveMenu.vue";
import MenuList, { type MenuItem } from "@/components/common/MenuList.vue";
import NoticeDialog from "@/components/notices/NoticeDialog.vue";
import ActionsDialog from "@/components/ticketComponents/ActionsDialog.vue";
import ApprovalBanner from "@/components/ticketComponents/ApprovalBanner.vue";
import { isLive, noticeService, type Notice } from "@nosdesk/core/services/noticeService";
import Icon from "@/components/common/Icon.vue";
import Modal from "@/components/Modal.vue";
import NotFoundIllustration from "@/components/common/NotFoundIllustration.vue";
import * as pool from "@nosdesk/core/sync/pool";
import ticketService from "@nosdesk/core/services/ticketService";
import { serverHasTicketNumbers } from "@nosdesk/core/services/instanceConfig";
import { apiTicketToSync } from "@/sync/stores/tickets";
import SectionCard from "@/components/common/SectionCard.vue";
import PluginSlot from "@/plugins/components/PluginSlot.vue";
import { usePluginActions, pluginActionScope, parsePluginMenuActionId } from "@/plugins/usePluginActions";
import { openPluginModal } from "@/plugins/usePluginModal";
import { useCreateTicketAction } from "@/composables/useCreateTicketAction";
import { DEFAULT_TICKET_VIEW, ticketListHref } from "@/utils/ticketListLink";


const route = useRoute();
const router = useRouter();
const authStore = useAuthStore();
const { assetsVisible } = useWorkspaceCapabilities();

// The ticket's place: staff only, and nothing while the Places area is off.
// A requester's ticket never mounts the card (the API answers them as it
// would for a ticket with no place).
const { isOff: featureOff } = useWorkspaceFeatures();
const placeVisible = computed(() => authStore.isTechnician && !featureOff('places'));
const placeCard = ref<InstanceType<typeof TicketPlaceCard> | null>(null);
const { isMobile: placeOnPhone } = useMobileDetection('md');
const fluent = useFluent();
const t = (k: string, args?: Record<string, string | number>) => fluent.$t(k, args);

// Resolve the registry's `{ value, labelKey }` shape into the
// `{ value, label }` shape TicketDetails expects. Computed so a
// locale flip re-renders the dropdowns without remounting.
const localizedPriorityOptions = computed(() =>
    PRIORITY_OPTIONS.map((opt) => ({ value: opt.value, label: t(opt.labelKey) })),
);

// The route carries the ticket's number (on an older server, its id); the
// view works on the id. The pool answers for a ticket it holds, and the
// resolver below fetches any other into it.
const routeNumber = computed(() =>
    route.params.number ? Number(route.params.number) : undefined,
);
const ticketId = computed(() => {
    const number = routeNumber.value;
    if (number === undefined) return undefined;
    return serverHasTicketNumbers() ? pool.ticketIdForNumber(number) : number;
});

// Categories (reference data; resolves the category chip + dropdown).
const categories = ref<TicketCategory[]>([]);
const categoryOptions = computed(() => [
    { value: '', label: t('tickets-category-none') },
    ...categories.value.map(cat => ({
        value: String(cat.id),
        label: cat.name,
        color: cat.color || undefined
    }))
]);

const loadCategories = async () => {
    try {
        categories.value = await categoryService.getCategories();
    } catch (err) {
        console.error('Failed to load categories:', err);
    }
};

// Pool-native ticket detail view-model: reads + optimistic writes all
// flow through the sync object pool (fed by the `ticket:<id>`
// bootstrap + live stream), replacing the REST-fetch + discrete-SSE
// composables (useTicketData / Comments / Relationships / Assets).
const {
    ticket,
    comments,
    devices,
    selectedPriority,
    selectedCategory,
    selectedWorkflowStateId,
    formattedCreatedDate,
    formattedModifiedDate,
    recentlyAddedCommentIds,
    updateWorkflowState,
    updatePriority,
    updateSlaOverride,
    updateCategory,
    updateClient,
    updateRequester,
    updateAssignee,
    updateTitle,
    updateDueDate,
    updateStartDate,
    updateDueTime,
    updateStartTime,
    updateEstimate,
    updateRecurrenceRule,
    updateResolutionNotes,
    updateTags,
    toggleWatch,
    setWatcher,
    deleteTicket,
    addComment,
    deleteComment,
    deleteAttachment,
    showLinkedTicketModal,
    showProjectModal,
    linkTicket,
    unlinkTicket,
    addToProject,
    removeFromProject,
    showDeviceModal,
    addDevice,
    removeDevice,
    recordView,
} = useTicketDetail(ticketId, categories);

// So the `#` pickers below don't offer the ticket being written on.
provideCurrentTicketId(ticketId);

// `error` is set when a subscribed ticket never lands in the pool
// (deleted, or no read access — the bootstrap silently streams
// nothing). Drives the not-found illustration.
const error = ref<string | null>(null);

// A number the pool doesn't hold (a cold load, or a ticket outside the
// workspace group): the server looks it up, and the ticket it returns joins
// the pool, so `ticketId` resolves and the subscription below takes over.
watch(
    routeNumber,
    async (number) => {
        if (number === undefined || !serverHasTicketNumbers()) return;
        if (pool.ticketIdForNumber(number) !== undefined) return;
        error.value = null;
        const epoch = pool.currentEpoch();
        try {
            const fetched = await ticketService.getTicketByNumber(number);
            if (pool.currentEpoch() === epoch) {
                pool.upsert("ticket", fetched.id, apiTicketToSync(fetched));
            }
        } catch {
            if (routeNumber.value === number) error.value = t("ticket-data-load-failed");
        }
    },
    { immediate: true },
);

// Sidebar's bell toggle emits without arguments — the facade needs the
// current user uuid to know whose watch flag to flip. Wrapping here
// keeps that lookup out of the child component.
function handleToggleWatch() {
    const uuid = authStore.user?.uuid;
    if (!uuid) return;
    void toggleWatch(uuid);
}

// Who else is on the ticket and what they are typing, from the ticket room's
// awareness; the live-updates stream's state for the connection badge.
const { isConnected } = useSSE();
const { otherViewers, previewOver, publishPreview } = useTicketPresence(ticketId);
const titlePreview = previewOver("title", () => ticket.value?.title);

// Typing in the header title, shown to colleagues on this ticket. The 1.1.5
// app reads previews from the live-updates stream, so they still go there
// until the app minimum passes this release.
function previewTitle(value: string) {
    const id = ticket.value?.id;
    if (id == null) return;
    publishPreview("title", value === ticket.value?.title ? null : value);
    void previewTicketField(id, "title", value).catch(() => {});
}

// Drag-to-link state
const { dragState } = useTicketDrag();
const isLinkDropTarget = ref(false);
let inactiveTimeout: ReturnType<typeof setTimeout> | null = null;

// Show drop zone affordance when dragging a ticket (that isn't this ticket)
const showDropAffordance = computed(() => {
    return dragState.value.isDragging &&
           dragState.value.ticket?.id !== ticket.value?.id;
});

// Plugin action contributions in the ticket overflow menu. Two kinds:
//   * Sidebar-panel actions (a panel that self-declares an action): selecting
//     one pokes the already-mounted sidebar iframe via an activation counter.
//   * Header actions (`ticket.header.action`): selecting one opens the plugin's
//     component in the on-demand modal surface (no persistent panel needed).
// `usePluginActions` owns the id format and the per-ticket activation counters
// (scoped so distinct tickets don't share state, and surviving component
// unmount). Scope is unset for pre-route / transitional states, which makes
// `activate` a no-op and the map empty.
const ticketActionScope = computed(() =>
    ticketId.value !== undefined ? pluginActionScope('ticket', ticketId.value) : undefined
);
const {
    items: pluginActionItems,
    activatedMap: pluginActionActivatedMap,
    activate: activatePluginAction,
} = usePluginActions('ticket.sidebar.panel', ticketActionScope);
const { items: pluginHeaderActionItems } = usePluginActions('ticket.header.action', ticketActionScope);

// Plugins consume the canonical `Ticket` shape. The pool-derived
// view-model is structurally narrower (denormalised workflow_state,
// no heavy email fields), so cast at the slot boundary — plugins read
// the common fields (id, title, status, assignee, ...) which the
// assembled object carries.
const pluginTicket = computed(() => ticket.value as unknown as Ticket);

// Overflow menu state: trigger sits in the page header next to
// the connection-status indicator. Hosts ticket-level actions
// (Flag for documentation, plugin-contributed actions) plus the
// destructive Delete option. Centralising these here keeps the
// sidebar focused on properties and removes the standalone
// red-Delete button from prime real estate.
const overflowMenuOpen = ref(false);
const overflowTriggerRef = ref<HTMLElement | null>(null);
const overflowAnchor = computed(() => ({
    type: 'element' as const,
    element: () => overflowTriggerRef.value,
}));
const showDeleteConfirm = ref(false);

/** A closed or merged ticket's place is what was true on the day. */
const placeReadonly = computed(
    () => !!ticket.value && (ticket.value.merged_into_ticket_id != null || !!ticket.value.closed_at),
);

const overflowMenuItems = computed<MenuItem[]>(() => {
    const items: MenuItem[] = [
        {
            id: 'flag-for-docs',
            label: t('tickets-menu-flag-for-docs'),
            icon: 'flag',
        },
    ];
    // Staff running an outage from this ticket tell requesters about it.
    if (authStore.isTechnician) {
        items.push({
            id: 'known-issue',
            label: t('tickets-menu-known-issue'),
            icon: 'info',
        });
    }

    // The place: added from here while the ticket has none (no card is
    // drawn then), and taken off from here on a phone, where the place block
    // has no card header to hold the control.
    if (placeVisible.value && ticket.value && !placeReadonly.value) {
        if (!placeCard.value?.hasPlace) {
            items.push({ id: 'place-add', label: t('ticket-place-add'), icon: 'mapPin' });
        } else if (placeOnPhone.value) {
            items.push({ id: 'place-remove', label: t('ticket-place-remove'), icon: 'mapPin' });
        }
    }

    // Both action kinds share the plugin group; divider above the first one.
    [...pluginActionItems.value, ...pluginHeaderActionItems.value].forEach((action, idx) => {
        items.push({
            id: action.id,
            label: action.label,
            iconUrl: action.icon,
            trailing: action.trailing,
            // Divider above the first plugin item so plugin
            // contributions read as a distinct group.
            divider: idx === 0,
        });
    });

    // Only admins may delete a ticket; the server refuses anyone else.
    if (authStore.isAdmin) {
        items.push({
            id: 'delete',
            label: t('tickets-menu-delete'),
            icon: 'trash',
            danger: true,
            divider: true,
        });
    }

    return items;
});

const queryCache = useQueryCache();
const flagMutation = useFlagTicketMutation();
const toast = useToastStore();

/** Mark this ticket as a knowledge gap. Idempotent: the backend
 *  attaches a fresh manual_flag signal to an existing open gap if
 *  one already covers the ticket, otherwise creates a new gap. */
const handleFlagForDocs = async () => {
    if (ticketId.value === undefined) return;
    const result = await flagMutation.mutateAsync({ ticketId: ticketId.value });
    if (result.kind === 'documented') {
        toast.info(t('ticket-flag-already-documented', { title: result.page.title }));
    } else if (result.kind === 'failed') {
        toast.error(t('ticket-flag-failed'));
    }
};

/**
 * Promote the current ticket to a documentation page. Creates a
 * draft page anchored to this ticket via a 'resolves' link
 * (the backend handler does both in one call), invalidates the
 * ticket's linked-docs query so the sidebar refreshes, and routes
 * the user to the new doc so they can edit straight away.
 */
const handleSaveAsDoc = async () => {
    if (!ticket.value || ticketId.value === undefined) return;
    const titleSeed = ticket.value.title?.trim() || `Ticket #${ticket.value.number}`;
    const result = await documentationService.createPageFromTicket(ticketId.value, {
        title: titleSeed,
        icon: '📄',
    });
    if (!result) return;
    queryCache.invalidateQueries({
        key: pageTicketLinkKeys.forTicket(ticketId.value),
    });
    router.push(docUrl({ slug: result.page.slug, id: result.page.id as number }));
};

// Known-issue notice linked to this ticket: post one, or update/end the live one.
const noticeDialogOpen = ref(false);
const liveNotice = ref<Notice | null>(null);
// A live notice not yet tied to any ticket: this ticket can become its incident.
const linkableNotice = ref<Notice | null>(null);
const openNoticeDialog = async () => {
    try {
        const notices = await noticeService.list();
        liveNotice.value =
            notices.find((n) => n.incident_ticket_id === ticketId.value && isLive(n)) ?? null;
        linkableNotice.value =
            notices.find((n) => n.incident_ticket_id === null && isLive(n)) ?? null;
    } catch {
        liveNotice.value = null;
        linkableNotice.value = null;
    }
    noticeDialogOpen.value = true;
};
const onNoticeSaved = (notice: Notice) => {
    noticeDialogOpen.value = false;
    toast.success(isLive(notice) ? t('notice-saved-live') : t('notice-saved-ended'));
};

// The live manual rules an agent can apply to this ticket. The Actions
// button shows only when there is at least one. Manual rules don't depend
// on the ticket yet, so one workspace-wide entry serves every ticket; put
// the id back in the key if per-ticket conditions arrive.
const applicableRulesQuery = useQuery({
    key: ['rules', 'applicable'],
    query: () => rulesService.pickableActions(ticketId.value as number),
    enabled: () => authStore.isTechnician && ticketId.value !== undefined,
    staleTime: 60_000,
});
const applicableRules = computed(() => applicableRulesQuery.data.value ?? []);
const actionsDialogOpen = ref(false);

// This ticket's values for reply variables, filled in by saved replies in
// the composer and by rule replies in the Actions dialog.
const brandingStore = useBrandingStore();
const templateVars = computed<TemplateVars>(() => ({
    ticket_id: ticket.value?.number,
    ticket_title: ticket.value?.title ?? '',
    // "Erased person" is a label, not a name to greet someone by.
    customer_name: isErased(ticket.value?.requester_user) ? '' : (ticket.value?.requester_user?.name ?? ''),
    tech_name: authStore.user?.name ?? '',
    app_name: brandingStore.appName,
}));

const handleOverflowSelect = (itemId: string) => {
    overflowMenuOpen.value = false;
    if (itemId === 'flag-for-docs') {
        handleFlagForDocs();
    } else if (itemId === 'known-issue') {
        void openNoticeDialog();
    } else if (itemId === 'place-add') {
        placeCard.value?.openPicker(overflowTriggerRef.value);
    } else if (itemId === 'place-remove') {
        placeCard.value?.remove();
    } else if (itemId === 'delete') {
        // Two-step destructive flow: opening the modal is the
        // first click, the modal's confirm button is the second.
        showDeleteConfirm.value = true;
    } else if (pluginHeaderActionItems.value.some((a) => a.id === itemId)) {
        // Header action: open the plugin's component in the on-demand modal,
        // handing it the current ticket as context.
        const parsed = parsePluginMenuActionId(itemId);
        if (parsed) {
            openPluginModal({
                pluginUuid: parsed.pluginUuid,
                componentName: parsed.componentName,
                slot: 'ticket.header.action',
                context: { ticket: pluginTicket.value },
            });
        }
    } else {
        // Sidebar-panel action: `activate` pokes the mounted iframe (no-ops on
        // any non-plugin id).
        activatePluginAction(itemId);
    }
};

const confirmDeleteTicket = () => {
    showDeleteConfirm.value = false;
    deleteTicket();
};

/** Internal-note comments on this ticket, in chronological order.
 *  Threaded into TicketDetails so the Resolution section can offer
 *  a one-click "Draft from notes" affordance that appends them to
 *  the resolution textarea. Reuses the comments ref so no extra
 *  API call is needed. */
const internalComments = computed(() => {
    return (comments.value ?? []).filter((c) => c.is_internal === true);
});

// Check if there are any comments with actual content (for print visibility)
const hasCommentsWithContent = computed(() => {
    if (!comments.value || comments.value.length === 0) return false;
    // Check if any comment has content or attachments
    return comments.value.some(comment =>
        (comment.content && comment.content.trim().length > 0) ||
        (comment.attachments && comment.attachments.length > 0)
    );
});

// Print visibility for the ticket article. The article body lives in
// the collaborative editor (Yjs over WebSocket), not the sync pool, so
// the detail view no longer has a cheap "is it empty?" signal to gate
// the print card on. Always render it; an empty article card on print
// is a minor cost versus pulling the doc body onto the change log.
const hasArticleContent = computed(() => true);

const setDropTargetActive = () => {
    isLinkDropTarget.value = true;
    if (inactiveTimeout) {
        clearTimeout(inactiveTimeout);
        inactiveTimeout = null;
    }
};

const setDropTargetInactive = () => {
    // Debounce to prevent flickering when moving over child elements
    inactiveTimeout = setTimeout(() => {
        isLinkDropTarget.value = false;
    }, 50);
};

const resetDropState = () => {
    isLinkDropTarget.value = false;
    if (inactiveTimeout) {
        clearTimeout(inactiveTimeout);
        inactiveTimeout = null;
    }
};

const handleLinkDrop = async (event: DragEvent) => {
    event.preventDefault();
    resetDropState();

    if (shouldSuppressTicketDrop() || ticket.value?.merged_into_ticket_id != null) {
        return;
    }

    // Try to get ticket ID from JSON data first
    let droppedTicketId: number | null = null;

    const jsonData = event.dataTransfer?.getData('application/json');
    if (jsonData) {
        try {
            const data = JSON.parse(jsonData);
            if (data.ticketId) {
                droppedTicketId = data.ticketId;
            }
        } catch {
            // Invalid JSON
        }
    }

    // Fallback to URL parsing
    if (!droppedTicketId) {
        const text = event.dataTransfer?.getData('text/plain');
        if (text) {
            droppedTicketId = parseTicketUrl(text.trim());
        }
    }

    if (droppedTicketId && droppedTicketId !== ticket.value?.id) {
        await linkTicket(droppedTicketId);
    }
};

// Document-level dragend cleanup (fires when drag ends anywhere)
const handleDocumentDragEnd = () => {
    resetDropState();
};

onMounted(() => {
    document.addEventListener('dragend', handleDocumentDragEnd);
});

onUnmounted(() => {
    document.removeEventListener('dragend', handleDocumentDragEnd);
    if (inactiveTimeout) {
        clearTimeout(inactiveTimeout);
    }
});

// Title editing pipeline. Two channels:
//   - preview: broadcast every typing pause to other viewers via
//     SSE. No DB write, no activity row.
//   - commit:  persist the final value via PATCH, which is what
//     stamps the activity log. Fires on idle (3s of no typing),
//     on blur, or on a hard 8s cap to bound unsaved work.
// Title editing lives in the SiteHeader. The previous sidebar Title
// field was deleted as part of the sidebar's flat-property-panel
// redesign; if SSE typing-preview ever returns, rewire SiteHeader
// through a `useFieldAutoSave` pipeline here.

// The ticket owns the header and tab while this view is mounted. A rename
// in the header is optimistic through the pool's push queue (same path as
// every other field).
usePageTitle({
    ticket: () => ticket.value as unknown as TitleableTicket | null,
    // A colleague's typing, shown in the header over the saved title.
    titlePreview: () => titlePreview.value,
    onTitleSave: async (title: string) => {
        try {
            await updateTitle(title);
        } finally {
            publishPreview("title", null);
        }
    },
    onTitlePreview: previewTitle,
});

// Load ticket on mount and route change
// Subscribe to the ticket's sync group so the pool bootstraps the
// ticket + its comments / attachments / device + ticket links /
// project memberships, then resolve the not-found case (the bootstrap
// silently streams nothing for a ticket the caller can't read or that
// doesn't exist). Reads come from the pool reactively; live changes
// arrive on the sync stream.
const ticketGroup = useGroupSubscription(() =>
    ticketId.value !== undefined ? `ticket:${ticketId.value}` : null,
);
const loadTicket = async () => {
    error.value = null;
    await ticketGroup.settled();
    if (!ticket.value) {
        error.value = t('ticket-data-load-failed');
        return;
    }
    recordView();
};

onMounted(async () => {
    // Reference data loads in parallel with the ticket subscription.
    loadCategories();

    if (ticketId.value !== undefined) {
        await loadTicket();
    }
});

watch(
    () => ticketId.value,
    async (newId) => {
        if (newId !== undefined) {
            await loadTicket();
        }
    },
);

useCreateTicketAction();

// Pull-to-refresh (Tauri app): the routed root is the scroll
// container (App.vue merges `h-full overflow-auto` onto it).
const rootEl = ref<HTMLElement | null>(null);
</script>

<template>
    <div ref="rootEl" class="flex-1">
        <PullToRefresh :target="rootEl" />
        <!-- Error state -->
        <div v-if="error" class="flex flex-col items-center justify-center min-h-[calc(100vh-8rem)] px-4 gap-4">
            <NotFoundIllustration />
            <LinkButton :to="ticketListHref({ view: DEFAULT_TICKET_VIEW })">{{ t('ticket-detail-back-to-tickets') }}</LinkButton>
        </div>

        <!-- Ticket content (layout always rendered; skeletons swap to real components) -->
        <div v-else class="flex flex-col">
            <!-- The title, first on the page on a phone (SiteHeader
                 teleports it in; from `sm` up it stays in the header). -->
            <PageTitleSlot class="mx-2.5 mt-3" />

            <!-- Navigation and actions bar (hidden on print). On a phone
                 the title sits just above it, so it starts closer. -->
            <div class="print:hidden pt-4 max-sm:pt-1 px-4 sm:px-6 flex justify-between items-center">
                <div class="flex items-center gap-4">
                    <template v-if="ticket">
                        <BackButton :fallbackRoute="ticketListHref({ view: DEFAULT_TICKET_VIEW })" />

                        <!-- Presence + connection status. In the steady
                             case (connected, no other viewers) this
                             collapses to empty space: nothing to say,
                             so don't say anything. The yellow dot
                             only surfaces during a degraded
                             connection; PresenceStack only renders
                             when at least one other viewer is here. -->
                        <div class="flex items-center gap-3 text-sm">
                            <div
                                v-if="!isConnected"
                                class="flex items-center gap-2"
                                :title="$t('ticket-detail-reconnecting-title')"
                            >
                                <div class="w-2 h-2 rounded-full bg-status-warning animate-pulse"></div>
                                <span class="text-secondary">{{ $t('ticket-detail-connecting') }}</span>
                            </div>
                            <PresenceStack :viewers="otherViewers" />
                        </div>
                    </template>
                    <!-- Skeleton back button -->
                    <div v-else class="h-8 w-24 bg-surface-alt rounded-lg animate-pulse"></div>
                </div>

                <div v-if="ticket" class="flex items-center gap-2">
                    <Button
                        v-if="applicableRules.length > 0"
                        variant="secondary"
                        size="sm"
                        icon="lightning"
                        @click="actionsDialogOpen = true"
                    >
                        {{ $t('ticket-actions-button') }}
                    </Button>
                    <button
                        ref="overflowTriggerRef"
                        type="button"
                        class="inline-flex items-center justify-center w-8 h-8 rounded-md text-tertiary hover:text-primary hover:bg-surface-hover transition-colors cursor-pointer"
                        :aria-expanded="overflowMenuOpen"
                        aria-haspopup="menu"
                        :title="$t('ticket-detail-more-actions')"
                        :aria-label="$t('ticket-detail-more-actions')"
                        @click="overflowMenuOpen = !overflowMenuOpen"
                    >
                        <Icon name="more" class="w-5 h-5" />
                    </button>
                </div>

                <ResponsiveMenu
                    :open="overflowMenuOpen"
                    :anchor="overflowAnchor"
                    :title="t('ticket-detail-more-actions')"
                    placement="bottom-end"
                    react-to-scroll="reposition"
                    :auto-focus="false"
                    role="menu"
                    popover-class="bg-surface border border-default rounded-lg shadow-lg py-1 min-w-[224px]"
                    @close="overflowMenuOpen = false"
                >
                    <MenuList :items="overflowMenuItems" @select="handleOverflowSelect" />
                </ResponsiveMenu>
            </div>

            <div class="flex flex-col gap-4 px-4 py-4 sm:px-6 mx-auto w-full max-w-8xl">
                <!-- Grid Container with named areas -->
                <div class="ticket-grid items-start">
                    <!-- Narrow column: metadata + sidebar sections. -->
                    <div class="ticket-details-column">
                        <!-- Details Sidebar -->
                        <div class="ticket-details flex flex-col gap-3">

                        <!-- Skeleton: Details -->
                        <SectionCard v-if="!ticket" content-padding="p-3">
                            <template #title>{{ $t('ticket-detail-section-details') }}</template>
                            <!-- Content (matches TicketDetails inner layout) -->
                            <div class="flex flex-col gap-3">
                                <!-- Title -->
                                <div class="flex flex-col gap-1.5">
                                    <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-title') }}</h3>
                                    <div class="bg-surface-alt rounded-lg border border-subtle min-h-[1.75rem] px-2 py-1">
                                        <div class="h-4 w-3/4 bg-surface-hover rounded animate-pulse"></div>
                                    </div>
                                </div>
                                <!-- Requester / Assignee -->
                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                    <div class="flex flex-col gap-1.5">
                                        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-requester') }}</h3>
                                        <div class="bg-surface-alt rounded-lg border border-subtle min-h-[44px] sm:min-h-[40px] flex items-center px-2.5 sm:px-3">
                                            <div class="w-7 h-7 sm:w-6 sm:h-6 rounded-full bg-surface-hover animate-pulse shrink-0"></div>
                                            <div class="h-4 w-20 bg-surface-hover rounded animate-pulse ml-2"></div>
                                        </div>
                                    </div>
                                    <div class="flex flex-col gap-1.5">
                                        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-assignee') }}</h3>
                                        <div class="bg-surface-alt rounded-lg border border-subtle min-h-[44px] sm:min-h-[40px] flex items-center px-2.5 sm:px-3">
                                            <div class="w-7 h-7 sm:w-6 sm:h-6 rounded-full bg-surface-hover animate-pulse shrink-0"></div>
                                            <div class="h-4 w-20 bg-surface-hover rounded animate-pulse ml-2"></div>
                                        </div>
                                    </div>
                                </div>
                                <!-- Status / Priority -->
                                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                    <div class="flex flex-col gap-1.5">
                                        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-status') }}</h3>
                                        <div class="bg-surface-alt rounded-lg border border-subtle min-h-[44px] sm:min-h-[40px] flex items-center px-3">
                                            <div class="h-4 w-16 bg-surface-hover rounded animate-pulse"></div>
                                        </div>
                                    </div>
                                    <div class="flex flex-col gap-1.5">
                                        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-priority') }}</h3>
                                        <div class="bg-surface-alt rounded-lg border border-subtle min-h-[44px] sm:min-h-[40px] flex items-center px-3">
                                            <div class="h-4 w-16 bg-surface-hover rounded animate-pulse"></div>
                                        </div>
                                    </div>
                                </div>
                                <!-- Category -->
                                <div class="flex flex-col gap-1.5">
                                    <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide">{{ $t('ticket-detail-prop-category') }}</h3>
                                    <div class="bg-surface-alt rounded-lg border border-subtle min-h-[44px] sm:min-h-[40px] flex items-center px-3">
                                        <div class="h-4 w-24 bg-surface-hover rounded animate-pulse"></div>
                                    </div>
                                </div>
                                <!-- Timestamps -->
                                <div class="pt-2 border-t border-default">
                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                        <div class="flex flex-col gap-1">
                                            <span class="text-xs text-tertiary uppercase tracking-wide font-medium">{{ $t('ticket-detail-prop-created') }}</span>
                                            <div class="h-5 w-28 bg-surface-hover rounded animate-pulse"></div>
                                        </div>
                                        <div class="flex flex-col gap-1">
                                            <span class="text-xs text-tertiary uppercase tracking-wide font-medium">{{ $t('ticket-detail-prop-last-modified') }}</span>
                                            <div class="h-5 w-28 bg-surface-hover rounded animate-pulse"></div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </SectionCard>

                        <!-- Drag-to-link wrapper. Drop events bubble from the
                             Linked Tickets row inside TicketDetails — wrapping
                             the whole sidebar means the user can release
                             anywhere in the sidebar and still link the
                             ticket, which matches the existing affordance. -->
                        <div
                            v-else
                            @dragenter.prevent="setDropTargetActive"
                            @dragover.prevent="setDropTargetActive"
                            @dragleave.prevent="setDropTargetInactive"
                            @drop.prevent="handleLinkDrop"
                            class="contents"
                        >
                            <MergedIntoBanner
                                v-if="ticket.merged_into_ticket_id != null"
                                :target-id="ticket.merged_into_ticket_id"
                                :actor="ticket.merged_by_user_uuid"
                                :when="ticket.merged_at"
                            />
                            <ApprovalBanner
                                v-if="ticket.approval_state"
                                :ticket-id="ticket.id"
                                :state="ticket.approval_state"
                            />
                            <TriageBanner :ticket-id="ticket.id" />
                            <SpamBanner
                                v-if="ticket.spam_suspected"
                                :ticket-id="ticket.id"
                                :can-delete="authStore.isAdmin"
                                @delete="showDeleteConfirm = true"
                            />
                            <MergedInField v-if="ticket" :ticket-id="ticket.id" />
                            <TicketDetails
                                :ticket="ticket"
                                :created-date="formattedCreatedDate"
                                :modified-date="formattedModifiedDate"
                                :selected-priority="selectedPriority"
                                :selected-category="selectedCategory"
                                :selected-workflow-state-id="selectedWorkflowStateId"
                                :priority-options="localizedPriorityOptions"
                                :category-options="categoryOptions"
                                :devices="devices"
                                :show-link-drop-affordance="showDropAffordance"
                                :is-link-drop-target="isLinkDropTarget"
                                :link-drop-drag-label="dragState.ticket ? (dragState.ticket.number !== undefined ? `#${dragState.ticket.number} ${dragState.ticket.title}` : dragState.ticket.title) : null"
                                :internal-comments="internalComments"
                                :readonly="ticket.merged_into_ticket_id != null"
                                :place-addable="placeVisible && !placeReadonly && !!placeCard?.addable"
                                @add-place="(anchor: HTMLElement | null) => placeCard?.openPicker(anchor)"
                                @update:selectedWorkflowStateId="updateWorkflowState"
                                @update:selectedPriority="updatePriority"
                                @update:selectedCategory="updateCategory"
                                @update:client="updateClient"
                                @update:requester="updateRequester"
                                @update:assignee="updateAssignee"
                                @update:dueDate="updateDueDate"
                                @update:startDate="updateStartDate"
                                @update:dueTime="updateDueTime"
                                @update:startTime="updateStartTime"
                                @update:estimate="updateEstimate"
                                @update:recurrenceRule="updateRecurrenceRule"
                                @update:resolutionNotes="updateResolutionNotes"
                                @update:slaOverride="updateSlaOverride"
                                @update:tag-ids="updateTags"
                                @toggle-watch="handleToggleWatch"
                                @set-watcher="setWatcher"
                                @add-device="showDeviceModal = true"
                                @remove-device="removeDevice"
                                @add-linked-ticket="showLinkedTicketModal = true"
                                @remove-linked-ticket="unlinkTicket"
                                @add-project="showProjectModal = true"
                                @remove-project="removeFromProject"
                                @save-as-doc="handleSaveAsDoc"
                            />
                        </div>

                        <!-- Sidebar surfaces that aren't part of the
                             property list: knowledge-gap pill plus
                             the plugin component slot. Page-level
                             actions live in the header overflow menu. -->
                        <template v-if="ticket">
                            <TicketGapFlag :ticket-id="ticket.id" />

                            <TicketLoansCard v-if="assetsVisible" :ticket-id="ticket.id" :requester-uuid="ticket.requester" :has-devices="devices.length > 0" />

                            <PluginSlot target="ticket.sidebar.panel" :context="{ ticket: pluginTicket }" :action-activated-map="pluginActionActivatedMap" />
                        </template>

                        </div>
                        <!-- Activity timeline (sync_actions event log: status,
                             assignee, priority, category changes + comments).
                             One instance, kept as a sibling of the details card
                             in the sidebar track so it sits under the metadata
                             on tablet/desktop. On mobile the columns flatten
                             (display:contents) and `order` drops it to the very
                             bottom, below the conversation — pure CSS, so
                             resizing never remounts it or refetches. Hidden on
                             print. -->
                        <!-- The place: beside the loans on desktop, and
                             directly under the title on a phone, above the
                             details and the description (order, below). -->
                        <div v-if="ticket && placeVisible" class="ticket-place">
                            <TicketPlaceCard
                                ref="placeCard"
                                :ticket-id="ticket.id"
                                :ticket-number="ticket.number"
                                :requester-uuid="ticket.requester"
                                :requester-name="ticket.requester_user?.name"
                                :readonly="placeReadonly"
                                :phone="placeOnPhone"
                            />
                        </div>
                        <div v-if="ticket" class="ticket-activity print:hidden">
                            <TicketActivity :ticket-id="ticket.id" />
                        </div>
                    </div>

                    <!--
                      Wide content column: ticket article on top, then
                      the comment timeline. The article is the original
                      message a customer sent (when the ticket was
                      created from email) or the running notes for the
                      ticket; visually it's the first entry in the
                      conversation.
                    -->
                    <div class="ticket-content-column">
                        <!-- Article -->
                        <!-- Skeleton: Article (matches CollaborativeTicketArticle) -->
                        <div v-if="!ticket" class="ticket-article rounded-xl print:hidden">
                            <SectionCard content-padding="p-4">
                                <template #title>{{ $t('ticket-detail-section-notes') }}</template>
                                <template #headerActions>
                                    <div class="w-5 h-5 rounded bg-surface-hover animate-pulse"></div>
                                    <div class="w-5 h-5 rounded bg-surface-hover animate-pulse"></div>
                                    <div class="w-5 h-5 rounded bg-surface-hover animate-pulse"></div>
                                </template>
                                <!-- Content area (matches min-h-[300px]) -->
                                <div class="flex-grow min-h-[300px] flex flex-col gap-3">
                                    <div class="h-4 w-full bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-5/6 bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-full bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-4/6 bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-0"></div>
                                    <div class="h-4 w-full bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-3/4 bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-full bg-surface-hover rounded animate-pulse"></div>
                                    <div class="h-4 w-2/3 bg-surface-hover rounded animate-pulse"></div>
                                </div>
                            </SectionCard>
                        </div>
                        <div
                            v-else
                            class="ticket-article rounded-xl"
                            :class="{ 'print:hidden': !hasArticleContent }"
                        >
                            <CollaborativeTicketArticle
                                :key="`article-${ticket.id}`"
                                :initial-content="''"
                                :ticket-id="ticket.id"
                                :ticket-number="ticket.number"
                                :readonly="ticket.merged_into_ticket_id != null"
                            />
                        </div>

                        <!-- Comments timeline -->
                        <!-- Skeleton: Comments (matches CommentsAndAttachments / SectionCard) -->
                        <div v-if="!ticket" class="ticket-comments rounded-xl print:hidden">
                            <SectionCard content-padding="p-3">
                                <template #title>{{ $t('ticket-detail-section-comments') }}</template>
                                <!-- Content -->
                                <div class="flex flex-col gap-3">
                                    <!-- Comment input (matches SimpleEditor min-height: 60px) -->
                                    <div class="bg-surface rounded-lg" style="min-height: 60px;">
                                        <div class="p-3">
                                            <div class="h-4 w-48 bg-surface-hover rounded animate-pulse"></div>
                                        </div>
                                    </div>
                                    <!-- Button row (matches Add + voice + file buttons) -->
                                    <div class="flex gap-2">
                                        <div class="flex-1 h-10 bg-surface-hover rounded-md animate-pulse"></div>
                                        <div class="h-10 w-11 bg-surface-alt border border-default rounded-md animate-pulse"></div>
                                        <div class="h-10 w-11 bg-surface-alt border border-default rounded-md animate-pulse"></div>
                                    </div>
                                </div>
                            </SectionCard>
                        </div>
                        <!-- Hidden on print if no comments exist -->
                        <div
                            v-else
                            class="ticket-comments rounded-xl"
                            :class="{ 'print:hidden': !hasCommentsWithContent }"
                        >
                            <CommentsAndAttachments
                                :can-manage-saved-replies="authStore.isAdmin"
                                :template-vars="templateVars"
                                :ticket-id="ticketId"
                                :comments="comments"
                                :current-user="
                                    authStore.user?.uuid || 'Unknown User'
                                "
                                :recently-added-comment-ids="
                                    recentlyAddedCommentIds
                                "
                                :readonly="ticket.merged_into_ticket_id != null"
                                :linked-ticket-ids="ticket.linkedTickets"
                                @add-comment="addComment"
                                @delete-attachment="deleteAttachment"
                                @delete-comment="deleteComment"
                                @link-ticket="linkTicket"
                            />
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <!-- Modals (hidden on print) -->
        <div class="print:hidden">
            <DeviceSelectionModal
                v-if="ticket"
                :show="showDeviceModal"
                :current-ticket-id="ticket.id"
                :existing-device-ids="devices.map((d) => d.id)"
                :requester-uuid="ticket.requester"
                @close="showDeviceModal = false"
                @select-device="addDevice"
            />

            <TicketPickerModal
                v-if="ticket"
                :show="showLinkedTicketModal"
                :exclude-ids="[ticket.id, ...ticket.linkedTickets]"
                @close="showLinkedTicketModal = false"
                @select="(t) => linkTicket(t.id)"
            />

            <ProjectSelectionModal
                v-if="ticket"
                :show="showProjectModal"
                :existing-project-ids="
                    ticket.projects?.map(id => Number(id)) || []
                "
                @close="showProjectModal = false"
                @select-project="addToProject"
            />

            <ActionsDialog
                v-if="ticketId !== undefined"
                :show="actionsDialogOpen"
                :ticket-id="ticketId"
                :rules="applicableRules"
                :vars="templateVars"
                @close="actionsDialogOpen = false"
            />

            <NoticeDialog
                :show="noticeDialogOpen"
                :notice="liveNotice"
                :linkable="linkableNotice"
                :ticket-id="ticketId ?? null"
                :default-title="ticket?.title ?? ''"
                @close="noticeDialogOpen = false"
                @saved="onNoticeSaved"
            />

            <!-- Delete confirmation. Triggered from the page-header
                 overflow menu; two-step flow keeps a destructive
                 action behind an explicit confirm gesture. -->
            <Modal
                :show="showDeleteConfirm"
                :title="$t('ticket-detail-delete-title')"
                @close="showDeleteConfirm = false"
            >
                <div class="flex flex-col items-center gap-4">
                    <div
                        class="mx-auto flex items-center justify-center h-12 w-12 rounded-full bg-status-error/20 mb-4"
                    >
                        <Icon name="warning" size="lg" class="text-status-error-ui" />
                    </div>
                    <h3 class="text-2xl font-medium text-primary mb-2">{{ $t('ticket-detail-delete-confirm-heading') }}</h3>
                    <p class="text-base text-secondary mb-6">
                        {{ $t('ticket-detail-delete-confirm-body') }}
                    </p>
                    <div class="flex justify-center gap-4">
                        <button
                            type="button"
                            class="px-4 py-2 bg-surface text-primary rounded-lg hover:bg-surface-hover transition-colors"
                            @click="showDeleteConfirm = false"
                        >
                            {{ $t('ticket-detail-delete-cancel') }}
                        </button>
                        <Button
                          @click="confirmDeleteTicket"
                          variant="danger"
                        >
                          {{ $t('ticket-detail-delete-confirm') }}
                        </Button>
                    </div>
                </div>
            </Modal>
        </div>
    </div>
</template>

<style scoped>
/*
 * Three breakpoints, three layouts:
 *
 *   Mobile (<1024px)       — single column, details quick-scan first.
 *   Tablet  (1024-1535px)  — two columns: details left, conversation
 *                            (article + comments folded) right wide.
 *   Desktop (≥1536px)      — three columns: details | article | comments
 *                            with comments taking the wide track. The
 *                            content-column wrapper dissolves via
 *                            `display: contents` so article and comments
 *                            become first-class grid items again.
 *
 * At every breakpoint the conversation gets the widest available
 * track. The earlier 3-column layout split it across two narrow
 * columns; this one keeps the metadata slim on the left and lets
 * the content stretch.
 */
.ticket-grid {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    width: 100%;
}

/* Mobile: dissolve the column wrappers so the details card, the
 * conversation, and the activity log become one flat flow we can order,
 * with the activity pinned to the very bottom. The activity is a single
 * instance that simply reorders here — no teleport, no remount, so
 * resizing the viewport never refetches it. */
.ticket-details-column,
.ticket-content-column {
    display: contents;
}

.ticket-details,
.ticket-article,
.ticket-comments,
.ticket-activity {
    width: 100%;
    min-width: 0;
}

/* The place leads on a phone. With nothing to show the card draws nothing,
 * and its wrapper takes no gap. */
.ticket-place { order: 0; width: 100%; min-width: 0; }
.ticket-place:not(:has(> *)) { display: none; }

.ticket-details  { order: 1; }
.ticket-article  { order: 2; }
.ticket-comments { order: 3; }
.ticket-activity { order: 4; }

/* Tablet (lg): 2 columns — details (with the activity beneath it) on
 * the left, conversation on the right. The column wrappers come back as
 * real flex columns; the order values above still apply within each, so
 * the activity stays under the metadata. */
@media (min-width: 1024px) {
    .ticket-grid {
        flex-direction: row;
        align-items: flex-start;
    }

    /* Narrow sidebar column on the left. Fixed-width, not a
     * fraction — metadata fields look cramped when scaled wide, and
     * pinning the width keeps the content column's growth
     * predictable. */
    .ticket-details-column {
        display: flex;
        flex-direction: column;
        gap: 1.5rem;
        flex: 0 0 360px;
        max-width: 360px;
        min-width: 320px;
    }

    /* Wide content column on the right, takes whatever's left after
     * the sidebar. `min-width: 0` so children that overflow (an
     * email body with a wide table, a `<pre>` with a long line)
     * scroll inside their container instead of pushing the column. */
    /* Beside the details' own cards: the same 12 px as between them. */
    .ticket-place {
        order: 1;
        margin-top: -0.75rem;
    }

    .ticket-content-column {
        display: flex;
        flex-direction: column;
        gap: 1.5rem;
        flex: 1 1 0;
        min-width: 0;
    }
}

/* Desktop (xl): 3 columns — details | article | comments. Only the
 * conversation wrapper dissolves via `display: contents` so the article
 * and comments get their own tracks. The details wrapper stays a real
 * column in track 1, so the activity log remains glued beneath the
 * metadata rather than dropping to the bottom of a tall shared row. */
@media (min-width: 1536px) {
    .ticket-grid {
        display: grid;
        grid-template-columns: 360px minmax(420px, 1fr) minmax(0, 1.5fr);
        gap: 1.5rem;
    }

    .ticket-details-column {
        grid-column: 1;
        max-width: none;
    }

    .ticket-content-column {
        display: contents;
    }

    .ticket-article {
        grid-column: 2;
        grid-row: 1;
        width: auto;
        min-width: 0;
    }

    .ticket-comments {
        grid-column: 3;
        grid-row: 1;
        width: auto;
        min-width: 0;
    }
}
</style>
