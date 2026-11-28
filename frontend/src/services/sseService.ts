import { ref, computed } from "vue";
import { logger } from '@nosdesk/core/utils/logger';
import { translate } from '@nosdesk/core/i18n';
import { useAuthStore } from "@/stores/auth";
import { sseStreamUrl } from "@nosdesk/core/transport";
import apiClient from "@nosdesk/core/apiClient";
import { retryDelay } from "@nosdesk/core/retryDelay";
import { activeWorkspaceSlug } from "@/services/activeWorkspace";

// Event handler type - uses unknown since SSE events have varying shapes
type EventHandler = (data: unknown) => void;

/**
 * The full set of SSE event names this client knows about. Used both
 * to derive the public `SSEEventType` literal and to register one
 * handler per event name on the underlying EventSource. Defining it
 * once here keeps the type and the runtime registration in sync.
 */
const ALL_SSE_EVENT_TYPES = [
  "ticket-updated",
  "ticket-created",
  "ticket-deleted",
  "ticket-merged",
  "comment-added",
  "comment-deleted",
  "asset-linked",
  "asset-unlinked",
  "asset-created",
  "asset-updated",
  "asset-deleted",
  "asset-usage-recorded",
  "asset-audit-recorded",
  "ticket-linked",
  "ticket-unlinked",
  "project-assigned",
  "project-unassigned",
  "viewers-changed",
  "ticket-field-previewed",
  "user-updated",
  "user-created",
  "user-deleted",
  "sync-actions",
  "heartbeat",
  "reconnect",
] as const;

// SSE Event types - exported for use in composables
export type SSEEventType = (typeof ALL_SSE_EVENT_TYPES)[number];

// SSE Service class optimized for performance
class SSEService {
  private eventSource: EventSource | null = null;
  private isConnected = ref(false);
  private isConnecting = ref(false);
  private lastError = ref<string | null>(null);
  private eventListeners = new Map<SSEEventType, Set<EventHandler>>();
  private reconnectTimeout: ReturnType<typeof setTimeout> | null = null;
  private reconnectAttempts = 0;
  /** The first wait between attempts, doubling after each failure up to
   *  30 s while the browser says it is offline, else 5 to 8 s (`retryDelay`).
   *  Reconnecting never gives up: a stream that stopped trying left the tab
   *  without live updates until a reload. */
  private readonly baseReconnectDelay = 1000;
  private sseToken: string | null = null;
  private tokenExpiryTime: number | null = null;
  /** The workspace selected when the cached token was asked for. The server
   *  binds the token to that workspace, and the stream refuses it under any
   *  other, so it is only reused while the same one is selected. */
  private tokenWorkspace: string | null = null;
  // Unique client ID assigned by the server on connection (for echo suppression)
  private _clientId: string | null = null;
  // Who wants the stream: the sync runtime, for as long as a workspace is open
  // (`start`/`stop`). Its topics never change while it is open, so moving
  // between pages never reopens it. Ticket presence rides the ticket's
  // collaboration room instead (`useTicketPresence`).
  private started = false;
  /** Bumped whenever the stream is torn down, so a connect still waiting on
   *  its token when that happened doesn't open a stream afterwards. */
  private connectGeneration = 0;
  /** The device went offline since the last `online` event. */
  private wentOffline = false;
  /** Whether the stream has opened since `start`. Every open after the first
   *  follows a gap in which events may have been missed. */
  private openedSinceStart = false;
  /** Told each time the stream opens again after a gap (see `onReopen`). */
  private reopenListeners = new Set<() => void>();

  private wanted(): boolean {
    return this.started;
  }

  constructor() {
    // Back online, or back to the tab: try now instead of waiting out the
    // backoff, which can be up to `maxReconnectDelay`.
    if (typeof window !== "undefined") {
      window.addEventListener("offline", () => {
        this.wentOffline = true;
      });
      window.addEventListener("online", () => {
        const afterOutage = this.wentOffline;
        this.wentOffline = false;
        this.resumeNow(afterOutage);
      });
      document.addEventListener("visibilitychange", () => {
        if (document.visibilityState === "visible") this.resumeNow(false);
      });
    }
  }

  /**
   * Reconnect at once if the stream is wanted but down. After an outage
   * (`restart`) the stream starts over even if it looks open or is still
   * connecting: a connection from before may be dead without knowing it, and
   * a token fetch from before may never answer.
   */
  private resumeNow(restart: boolean): void {
    if (!this.wanted()) return;
    if (!restart && (this.eventSource || this.isConnecting.value)) return;
    this.cleanup();
    this.isConnected.value = false;
    this.isConnecting.value = false;
    this.reconnectAttempts = 0;
    void this.connect();
  }

  /** SSE connection client ID (assigned by server, unique per tab/connection) */
  get clientId(): string | null {
    return this._clientId;
  }

  // Connection status
  get connectionStatus() {
    return computed(() => ({
      isConnected: this.isConnected.value,
      isConnecting: this.isConnecting.value,
      error: this.lastError.value,
      reconnectAttempts: this.reconnectAttempts,
    }));
  }

  // Get SSE token from backend with caching
  private async getSseToken(): Promise<string> {
    // `tokenExpiryTime` already has the refresh buffer subtracted (see below),
    // so this is a plain comparison. The buffer is served by the backend rather
    // than hardcoded here: the token TTL is deliberately short because it
    // travels in the URL, and a buffer larger than the TTL would mean the cache
    // never hits and every connect re-mints.
    const workspace = activeWorkspaceSlug();
    if (
      this.sseToken &&
      this.tokenExpiryTime &&
      Date.now() < this.tokenExpiryTime &&
      this.tokenWorkspace === workspace
    ) {
      return this.sseToken;
    }

    const authStore = useAuthStore();

    if (!authStore.isAuthenticated) {
      throw new Error("No authentication token available");
    }

    try {
      // Bounded, so a request that never answers is retried instead.
      const response = await apiClient.post("/events/token", undefined, { timeout: 10_000 });
      const data = response.data;

      // Cache the token and the moment we should stop using it (expiry minus
      // the backend-served refresh buffer), falling back to half the TTL if an
      // older backend omits the field.
      this.sseToken = data.sse_token;
      this.tokenWorkspace = workspace;
      const bufferSecs = data.refresh_buffer ?? data.expires_in * 0.5;
      this.tokenExpiryTime =
        Date.now() + Math.max(0, data.expires_in - bufferSecs) * 1000;

      return this.sseToken!;
    } catch (error) {
      const axiosError = error as { response?: { status?: number } };
      throw new Error(
        `Failed to get SSE token: ${axiosError.response?.status || 'Network error'}`
      );
    }
  }

  // Setup event handlers efficiently using a single generic handler
  private setupEventHandlers() {
    if (!this.eventSource) return;

    // Handle the initial "connected" event to capture our client ID
    this.eventSource.addEventListener("connected", (event: MessageEvent) => {
      try {
        const data = JSON.parse(event.data);
        if (data.client_id) {
          this._clientId = data.client_id;
          logger.debug(
            `%c[SSE] Client ID assigned: ${this._clientId}`,
            "color: #22c55e; font-weight: bold"
          );
        }
      } catch (error) {
        logger.error("SSE: Failed to parse connected event:", error);
      }
    });

    // Generic handler for all event types - DRY principle
    const handleEvent = (event: MessageEvent) => {
      const eventType = event.type as SSEEventType;

      logger.debug(
        `[SSE] Raw event from EventSource: ${eventType}`,
        {
          type: eventType,
          rawData: event.data,
          timestamp: new Date().toISOString(),
        }
      );

      // Skip heartbeat events
      if (eventType === "heartbeat") return;

      // Handle server-requested reconnects
      if (eventType === "reconnect") {
        this.handleReconnectRequest();
        return;
      }

      try {
        const data = JSON.parse(event.data);

        // Echo suppression: skip events that originated from this client
        if (this._clientId && data.source_client_id === this._clientId) {
          logger.debug(
            `%c[SSE] Skipping echo from own client: ${eventType}`,
            "color: #f59e0b; font-weight: bold"
          );
          return;
        }

        // Strip source_client_id from data before passing to listeners
        // (consumers don't need to know about it)
        if (data.source_client_id !== undefined) {
          delete data.source_client_id;
        }

        logger.debug(`[SSE] Parsed event data: ${eventType}`, { parsedData: data });
        this.emit(eventType, data);
      } catch (error) {
        logger.error(`SSE: Failed to parse ${eventType}:`, error);
      }
    };

    // Register the generic handler for every known event name. The
    // single source of truth lives in ALL_SSE_EVENT_TYPES at the top
    // of this file, so the runtime registration and the SSEEventType
    // union can never drift apart.
    ALL_SSE_EVENT_TYPES.forEach((eventType) => {
      this.eventSource!.addEventListener(eventType, handleEvent);
    });
  }

  // Connection handlers
  private setupConnectionHandlers() {
    if (!this.eventSource) return;

    this.eventSource.onopen = () => {
      this.isConnected.value = true;
      this.isConnecting.value = false;
      this.lastError.value = null;
      this.reconnectAttempts = 0;
      logger.debug("[SSE Connection] connected successfully", {
        timestamp: new Date().toISOString(),
      });
      const reopened = this.openedSinceStart;
      this.openedSinceStart = true;
      if (reopened) this.notifyReopen();
    };

    this.eventSource.onerror = () => {
      this.handleConnectionError();
    };
  }

  // Handle connection errors
  private handleConnectionError() {
    this.isConnected.value = false;
    this.isConnecting.value = false;
    this.lastError.value = translate('sse-connection-failed', undefined, 'Connection failed');

    // EventSource doesn't say why the stream failed, and a refused one (403,
    // say a token bound to a workspace no longer selected) looks the same as
    // a dropped connection. Retrying with the same token would be refused
    // until it expires, so the next attempt asks for a fresh one.
    this.dropToken();
    this.cleanup();
    this.scheduleReconnection();
  }

  // Handle server-requested reconnection
  private handleReconnectRequest() {
    this.cleanup();
    this.reconnectAttempts = 0; // Reset attempts for server-requested reconnects
    this.connect();
  }

  // Schedule reconnection with exponential backoff
  private scheduleReconnection() {
    if (this.reconnectTimeout) {
      clearTimeout(this.reconnectTimeout);
      this.reconnectTimeout = null;
    }
    if (!this.wanted()) return;

    const offline = typeof navigator !== "undefined" && navigator.onLine === false;
    const delay = retryDelay(this.reconnectAttempts, this.baseReconnectDelay, offline);

    this.reconnectTimeout = setTimeout(() => {
      this.reconnect();
    }, delay);
  }

  // Reconnect
  private async reconnect() {
    if (this.isConnecting.value) return;

    this.reconnectAttempts++;

    try {
      await this.connect();
    } catch (error) {
      logger.error("SSE: Reconnection failed:", error);
      this.scheduleReconnection();
    }
  }

  /** Open the stream for the sync runtime; held until `stop`. */
  start(): void {
    if (!this.started) this.openedSinceStart = false;
    this.started = true;
    void this.connect();
  }

  /** Close the stream (workspace teardown, logout). */
  stop(): void {
    this.started = false;
    this.openedSinceStart = false;
    this.disconnect();
  }

  /**
   * Run `listener` each time the stream opens again after having been open
   * since `start`: a reconnect, whatever caused it. The stream carries no
   * replay, so whatever was sent while it was down is the listener's to
   * fetch. Returns a function that removes it.
   */
  onReopen(listener: () => void): () => void {
    this.reopenListeners.add(listener);
    return () => {
      this.reopenListeners.delete(listener);
    };
  }

  private notifyReopen(): void {
    for (const listener of this.reopenListeners) {
      try {
        listener();
      } catch (error) {
        logger.error("[SSE] Error in reopen listener:", error);
      }
    }
  }

  // Connect to SSE
  async connect(): Promise<void> {
    // Don't connect if already connected or connecting, or nobody holds it
    if (this.eventSource || this.isConnecting.value || !this.wanted()) {
      return;
    }

    // Check authentication
    const authStore = useAuthStore();
    if (!authStore.isAuthenticated) {
      this.lastError.value = translate('sse-no-auth-token', undefined, 'Not signed in');
      return;
    }

    this.isConnecting.value = true;
    this.lastError.value = null;
    const generation = this.connectGeneration;

    try {
      // Get SSE token
      const sseToken = await this.getSseToken();
      // Torn down while the token was on its way; a newer connect owns it.
      if (generation !== this.connectGeneration) return;

      // Build URL. `topics` declares the subscription set: the caller's
      // personal topic for targeted notifications plus the shared global
      // topic. The server binds `user` to the authenticated caller and adds
      // the workspace's sync feed itself.
      const topicTokens = ["user", "global"];
      // Released while the token was being fetched.
      if (!this.wanted()) {
        this.isConnecting.value = false;
        return;
      }
      const params = new URLSearchParams({
        sse_token: sseToken,
        topics: topicTokens.join(","),
      });
      const url = sseStreamUrl(params.toString());

      // Create EventSource
      this.eventSource = new EventSource(url);

      // Setup handlers
      this.setupConnectionHandlers();
      this.setupEventHandlers();
    } catch (error) {
      if (generation !== this.connectGeneration) return;
      logger.error("SSE: Failed to connect:", error);
      this.isConnecting.value = false;
      this.lastError.value =
        error instanceof Error ? error.message : "Connection failed";

      // Schedule reconnect on connection failure
      this.scheduleReconnection();
    }
  }

  // Disconnect. Listeners stay registered: each owner removes its own (the
  // sync bridge outlives every ticket view that opens and closes the stream,
  // and clearing them here left later streams with no `sync-actions` handler).
  disconnect(): void {
    this.cleanup();
    this.dropToken();
    this.isConnected.value = false;
    this.isConnecting.value = false;
    this.lastError.value = null;
    this.reconnectAttempts = 0;
    this._clientId = null;
  }

  private dropToken(): void {
    this.sseToken = null;
    this.tokenExpiryTime = null;
    this.tokenWorkspace = null;
  }

  // Cleanup resources
  private cleanup(): void {
    this.connectGeneration++;
    if (this.eventSource) {
      this.eventSource.close();
      this.eventSource = null;
    }

    if (this.reconnectTimeout) {
      clearTimeout(this.reconnectTimeout);
      this.reconnectTimeout = null;
    }
  }

  // Emit event to listeners
  private emit(eventType: SSEEventType, data: unknown): void {
    const listeners = this.eventListeners.get(eventType);

    if (import.meta.env.DEV) {
      console.log(`%c[SSE] Emitting event: ${eventType}`, 'color: #10b981; font-weight: bold', {
        data,
        listenerCount: listeners?.size || 0,
      });
    }

    if (listeners && listeners.size > 0) {
      listeners.forEach((listener) => {
        try {
          listener(data);
        } catch (error) {
          console.error(`[SSE] Error in ${eventType} listener:`, error);
        }
      });
    }
  }

  // Add event listener
  addEventListener(eventType: SSEEventType, listener: EventHandler): void {
    if (!this.eventListeners.has(eventType)) {
      this.eventListeners.set(eventType, new Set());
    }
    this.eventListeners.get(eventType)!.add(listener);
  }

  // Remove event listener
  removeEventListener(eventType: SSEEventType, listener: EventHandler): void {
    const listeners = this.eventListeners.get(eventType);
    if (listeners) {
      listeners.delete(listener);
      if (listeners.size === 0) {
        this.eventListeners.delete(eventType);
      }
    }
  }

  // Manual reconnection trigger
  async triggerReconnection(): Promise<void> {
    this.reconnectAttempts = 0;
    await this.reconnect();
  }
}

// Singleton instance
let sseServiceInstance: SSEService | null = null;

const getSSEService = (): SSEService => {
  if (!sseServiceInstance) {
    sseServiceInstance = new SSEService();
  }
  return sseServiceInstance;
};

// Vue 3 composable
export function useSSE() {
  const sseService = getSSEService();

  return {
    // State
    isConnected: computed(() => sseService.connectionStatus.value.isConnected),
    isConnecting: computed(
      () => sseService.connectionStatus.value.isConnecting,
    ),
    error: computed(() => sseService.connectionStatus.value.error),
    reconnectAttempts: computed(
      () => sseService.connectionStatus.value.reconnectAttempts,
    ),

    // Methods
    start: sseService.start.bind(sseService),
    stop: sseService.stop.bind(sseService),
    addEventListener: sseService.addEventListener.bind(sseService),
    removeEventListener: sseService.removeEventListener.bind(sseService),
    onReopen: sseService.onReopen.bind(sseService),
    triggerReconnection: sseService.triggerReconnection.bind(sseService),
  };
}

/**
 * Get the current SSE client ID for use in API request headers.
 * Returns null if not connected.
 */
export function getSSEClientId(): string | null {
  return getSSEService().clientId;
}
