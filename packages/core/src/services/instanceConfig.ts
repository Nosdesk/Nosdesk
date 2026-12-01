/**
 * Instance-level frontend config (`GET /api/config`).
 *
 * Fetched once at startup so the SPA knows where the selected workspace lives in
 * the URL before it wires up routing. Instance-global (identical for every
 * workspace); per-workspace config lives behind auth.
 */
import { computed, readonly, ref, type Ref } from 'vue';
import apiClient from '../apiClient';
import { logger } from '../utils/logger';
import { isStaffWorkspaceRole } from '../types/user';
import type { WorkspaceRole } from '../types/workspace';

/** Where the selected workspace lives in the URL. */
export type WorkspaceRouting = 'host' | 'path';

/** Whether this instance is the managed hosted SaaS or a self-hosted install. */
export type DeploymentMode = 'hosted' | 'self_hosted';

interface InstanceConfig {
  workspace_routing: WorkspaceRouting;
  deployment_mode: DeploymentMode;
  inbound_forwarding_enabled: boolean;
  /** Control-plane dashboard base URL (hosted mode); '' when unset. */
  control_plane_url: string;
  /** The signed-in person's own Nosdesk account settings (hosted). */
  account_url?: string;
  /** Hosted: the domain workspace portals sit under (`<slug>.<domain>`). */
  portal_domain?: string;
  /** Tickets carry a per-workspace number that URLs use. */
  ticket_numbers?: boolean;
  /** The Nosdesk release this server runs. */
  server_version?: string;
  /** The largest attachment `/upload` accepts, in MB. Absent before 1.1.5. */
  max_file_size_mb?: number;
  /** Extensions `/upload` refuses, lowercase, no dot. Absent before 1.1.5. */
  blocked_file_extensions?: string[];
  /** `POST /files/token` mints a file token the file routes take in `?token=`. */
  file_tokens?: boolean;
  /** The operator turned maps and geocoding on. Absent when off. */
  location_enabled?: boolean;
  /** Where map tiles come from; null when tiles are off. Sent only with
   *  `location_enabled`. */
  tile_base?: string | null;
  /** The tile archive version tile URLs carry. Sent only with
   *  `location_enabled`. */
  tile_archive_version?: string;
}

// Default 'host': the subdomain / self-hosted model every current deployment
// runs. A pending or failed fetch keeps today's behaviour and never activates
// the single-origin slug-in-path routing.
let workspaceRouting: WorkspaceRouting = 'host';

// Default 'self_hosted': the conservative, backward-compatible default. Hosted-
// aware UI that hides infrastructure must still rely on backend enforcement (the
// API redacts platform secrets regardless of this client hint), so a config blip
// can never leak.
let deploymentMode: DeploymentMode = 'self_hosted';

// Default false: forwarding-based inbound email needs an instance inbound
// domain (the hosted SES-receiving path), absent on self-host. The admin UI
// hides the forwarding channel type until the config confirms it's available.
let inboundForwardingEnabled = false;

// Control-plane dashboard base URL, hosted mode only. Empty by default and
// until the config resolves; the hosted "add member" hand-off renders its link
// only when this is non-empty (unset -> a plain explainer, never a dead form).
let controlPlaneUrl = '';
let accountUrl = '';
// Hosted: workspace portals live at `<slug>.<portalDomain>`. Empty otherwise.
let portalDomain = '';

// Default true: this build's own server numbers tickets. Only a resolved config
// from an older server (the mobile app can reach one) turns it off, and there
// a URL's ticket number is the ticket's id.
let ticketNumbers = true;

// The release `/api/config` reports; empty until it resolves.
let serverVersion = '';

// The largest upload the server accepts, in bytes; null until the config
// resolves, or from a server older than 1.1.5 that doesn't say.
let maxUploadBytes: number | null = null;

// The extensions the server refuses to store, whatever the file holds; empty
// until the config resolves, or from a server older than 1.1.5.
let blockedExtensions: ReadonlySet<string> = new Set();

// Whether the server mints file tokens, so a media element can load a file
// straight from it. False until the config says so: an older server doesn't,
// and the app keeps loading through its own proxy there.
let fileTokens = false;

// Maps and geocoding, which the operator turns on for the whole server. Off
// until the config says so: an older server, or one with location off, sends
// neither key.
let locationEnabled = false;
let tileBase: string | null = null;
let tileArchiveVersion: string | null = null;

// Memoised so bootstrap and the router guard share one fetch. The guard awaits
// this before reading the routing mode, so a cold load (hard refresh, deep link)
// resolves the mode BEFORE the workspace guard decides. Otherwise a slugged URL
// is judged in the 'host' default and wrongly 404'd while the fetch is in flight.
let configPromise: Promise<void> | null = null;

// Reactive latch: flips true once the fetch SUCCEEDS (a failure clears the memo
// to retry, see fetchInstanceConfig). Lets the workspace-ready gate tell "still
// the 'host' default because we haven't resolved yet" from a real answer, so it
// never acts on the pre-fetch default. Owned here (the fetch's owner) so nothing
// fires a premature /config request just to observe completion.
const configResolved = ref(false);

/**
 * How long the boot-critical `/config` request may hang before we give up.
 *
 * Both `bootstrap()` and the router's workspace guard await this fetch, so a
 * request that never settles blocks `app.mount()` and the initial navigation
 * together — the app renders nothing, logs nothing, and never recovers. That is
 * not hypothetical: a device with broken DNS showed a permanently blank screen
 * with a clean console, because the request neither resolved nor rejected.
 *
 * "Never rejects" is not "always settles". Bounding the wait converts an
 * unrecoverable hang into an ordinary failure, which the catch below already
 * handles correctly: the memo clears, the next caller retries, `configResolved`
 * stays false so workspace gates stay shut, and the app mounts and can show a
 * real connection error instead of a white rectangle.
 */
const CONFIG_REQUEST_TIMEOUT_MS = 5000;

/** Reject after `ms`, clearing the timer when the race is decided. */
function rejectAfter(ms: number): { promise: Promise<never>; cancel: () => void } {
  let timer: ReturnType<typeof setTimeout>;
  const promise = new Promise<never>((_, reject) => {
    timer = setTimeout(
      () => reject(new Error(`instance config request timed out after ${ms}ms`)),
      ms,
    );
  });
  return { promise, cancel: () => clearTimeout(timer) };
}

/**
 * Fetch instance config once per server. The endpoint is public, so it's safe
 * before auth. Idempotent: repeat calls share one in-flight/settled promise. A
 * failed fetch clears the memo so the next call retries instead of latching the
 * 'host' default; resetInstanceConfig() re-arms it when the server changes.
 * Bounded by {@link CONFIG_REQUEST_TIMEOUT_MS} so an unreachable server fails
 * rather than hanging every awaiting caller.
 */
export function fetchInstanceConfig(): Promise<void> {
  if (!configPromise) {
    configPromise = (async () => {
      try {
        const deadline = rejectAfter(CONFIG_REQUEST_TIMEOUT_MS);
        const { data } = await Promise.race([
          apiClient.get<InstanceConfig>('/config'),
          deadline.promise,
        ]).finally(deadline.cancel);
        if (data?.workspace_routing === 'path' || data?.workspace_routing === 'host') {
          workspaceRouting = data.workspace_routing;
        }
        if (data?.deployment_mode === 'hosted' || data?.deployment_mode === 'self_hosted') {
          deploymentMode = data.deployment_mode;
        }
        if (typeof data?.inbound_forwarding_enabled === 'boolean') {
          inboundForwardingEnabled = data.inbound_forwarding_enabled;
        }
        if (typeof data?.account_url === 'string') {
          accountUrl = data.account_url;
        }
        if (typeof data?.control_plane_url === 'string') {
          controlPlaneUrl = data.control_plane_url;
        }
        if (typeof data?.portal_domain === 'string') {
          portalDomain = data.portal_domain;
        }
        ticketNumbers = data?.ticket_numbers === true;
        if (typeof data?.server_version === 'string') {
          serverVersion = data.server_version;
        }
        if (typeof data?.max_file_size_mb === 'number' && data.max_file_size_mb > 0) {
          maxUploadBytes = data.max_file_size_mb * 1024 * 1024;
        }
        if (Array.isArray(data?.blocked_file_extensions)) {
          blockedExtensions = new Set(
            data.blocked_file_extensions.filter((e): e is string => typeof e === 'string').map((e) => e.toLowerCase()),
          );
        }
        fileTokens = data?.file_tokens === true;
        locationEnabled = data?.location_enabled === true;
        tileBase =
          locationEnabled && typeof data?.tile_base === 'string' && data.tile_base !== ''
            ? data.tile_base
            : null;
        tileArchiveVersion =
          locationEnabled &&
          typeof data?.tile_archive_version === 'string' &&
          data.tile_archive_version !== ''
            ? data.tile_archive_version
            : null;
        configResolved.value = true;
      } catch (e) {
        logger.error('Failed to fetch instance config; will retry on next call', e);
        // A failed fetch must NOT latch the 'host' default for the session. Clear
        // the memo so the next caller (e.g. the router guard, once the mobile
        // base URL is configured) retries. Leaving configResolved false keeps
        // workspace-ready gates closed rather than firing header-less.
        configPromise = null;
      }
    })();
  }
  return configPromise;
}

/**
 * Forget the cached instance config so the next {@link fetchInstanceConfig}
 * re-resolves it. The config is SERVER-SPECIFIC (routing topology differs per
 * instance), so the mobile transport calls this whenever it points at a new
 * server: without it, a value fetched against the default/bootstrap server (or a
 * pre-server-selection failed fetch) would leak across and strand the app in the
 * wrong routing mode for the whole session.
 */
export function resetInstanceConfig(): void {
  configPromise = null;
  configResolved.value = false;
  workspaceRouting = 'host';
  deploymentMode = 'self_hosted';
  inboundForwardingEnabled = false;
  controlPlaneUrl = '';
  accountUrl = '';
  ticketNumbers = true;
  serverVersion = '';
  maxUploadBytes = null;
  blockedExtensions = new Set();
  portalDomain = '';
  fileTokens = false;
  locationEnabled = false;
  tileBase = null;
  tileArchiveVersion = null;
}

/** Reactive: `true` once {@link fetchInstanceConfig} has settled (success or
 *  failure). Consumers gating on the routing mode read this so they don't act
 *  on the pre-fetch 'host' default. */
export const instanceConfigResolvedRef: Readonly<Ref<boolean>> = readonly(configResolved);

/** Where the workspace lives in the URL. 'host' until the config resolves. */
export function getWorkspaceRouting(): WorkspaceRouting {
  return workspaceRouting;
}

/** Whether this server gives tickets a per-workspace number that URLs carry.
 *  On an older server a URL's ticket number is the ticket's id. */
export function serverHasTicketNumbers(): boolean {
  return ticketNumbers;
}

/** The Nosdesk release this server runs; '' until the config resolves. */
/** Hosted: the domain workspace portals sit under; '' when not known. */
export function getPortalDomain(): string {
  return portalDomain;
}

export function getServerVersion(): string {
  return serverVersion;
}

/** The largest upload the server accepts, in bytes; null when not known. */
export function getServerMaxUploadBytes(): number | null {
  return maxUploadBytes;
}

/** The extensions the server refuses (lowercase, no dot); empty when not known. */
export function getServerBlockedExtensions(): ReadonlySet<string> {
  return blockedExtensions;
}

/** Whether the server mints file tokens (`POST /files/token`); false until
 *  the config resolves, and from a server that predates them. */
export function serverMintsFileTokens(): boolean {
  return fileTokens;
}

/** Whether the operator turned maps and geocoding on for this server; false
 *  until the config resolves. A workspace's own `maps` engine decides the rest. */
export function isLocationEnabled(): boolean {
  return locationEnabled;
}

/** Where map tiles come from, without a trailing slash; null while location is
 *  off, tiles are off, or the config hasn't resolved. */
export function getTileBase(): string | null {
  return tileBase;
}

/** The tile archive version tile URLs carry; null while location is off or the
 *  config hasn't resolved. Tile URLs need it with {@link getTileBase}. */
export function getTileArchiveVersion(): string | null {
  return tileArchiveVersion;
}

/** The instance's deployment mode. 'self_hosted' until the config resolves. */
export function getDeploymentMode(): DeploymentMode {
  return deploymentMode;
}

/** True on the managed hosted SaaS. Use to hide operator/infra-only admin UI. */
export function isHostedDeployment(): boolean {
  return deploymentMode === 'hosted';
}

/** Reactive form of {@link isHostedDeployment}. Recomputes when the config
 *  fetch settles or resets, so a component built before `/api/config` resolves
 *  still updates (the plain getter reads a module `let` and won't re-evaluate). */
export const isHostedDeploymentRef = computed<boolean>(
  // `deploymentMode` is only ever 'hosted' after the latch flips (and reset
  // clears both), so gating on the latch gives the same result while making
  // the reactive dependency explicit.
  () => configResolved.value && deploymentMode === 'hosted',
);

/** Whether a workspace ROLE is externally managed (control-plane-owned) in this
 *  deployment: a billed staff seat (owner/admin/agent) on a hosted instance.
 *  The single client-side reflection of the server's
 *  `staff_identity_externally_managed` boundary. Reactive: read inside a
 *  computed. */
export function isRoleExternallyManaged(role?: WorkspaceRole | null): boolean {
  return isHostedDeploymentRef.value && isStaffWorkspaceRole(role);
}

/** As {@link isRoleExternallyManaged}, keyed on a user object, so the product
 *  hands staff management off to the control plane instead of exposing local
 *  controls. Requesters and self-hosted are always locally managed. */
export function isIdentityExternallyManaged(
  user?: { workspace_role?: WorkspaceRole | null; managed_by?: 'workspace' | 'nosdesk_account' } | null,
): boolean {
  if (!user) return false;
  // The server's answer (staff in any workspace, fail closed) when present;
  // the current-workspace role only for records built without it.
  if (user.managed_by) return user.managed_by === 'nosdesk_account';
  return isRoleExternallyManaged(user.workspace_role);
}

/** True when forwarding-based inbound email is available on this instance. */
export function isInboundForwardingEnabled(): boolean {
  return inboundForwardingEnabled;
}

/** Your own Nosdesk account settings (hosted); '' when not configured. */
export function getAccountUrl(): string {
  return accountUrl;
}

/** Control-plane dashboard base URL (hosted mode); '' when unset. Consumers
 *  render a hand-off link only when non-empty. */
export function getControlPlaneUrl(): string {
  return controlPlaneUrl;
}
