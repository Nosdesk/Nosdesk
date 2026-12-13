import apiClient from '../apiClient';
import { logger } from '../utils/logger';
import type { User, LoginCredentials } from '../types/user';
import type { RegionalSettings, RegionalUpdate } from './regionalService';

export interface OnboardingStatus {
  requires_setup: boolean;
  user_count: number;
  microsoft_auth_enabled: boolean;
  oidc_enabled: boolean;
  oidc_display_name?: string;
  /** Local credential auth (password + passkey) is disabled and the
   * platform OIDC is the only sign-in path (hosted mode). The login view
   * hides the local forms and auto-initiates SSO. */
  local_auth_disabled?: boolean;
  /** The first admin adds a second factor before reaching the workspace
   * (`REQUIRE_ADMIN_MFA`). Absent from older servers; read as true, the
   * server's default. */
  admin_mfa_required?: boolean;
  /** While setup is required, what the first admin may set the workspace's
   * region to on the setup form. Absent from older servers. */
  regional_options?: RegionalSettings['options'];
  /** Set on the stand-in answer used when the server couldn't be asked; the
   * server never sends it. */
  assumed?: boolean;
}

/// Mirrors the JSON shape returned by `GET /api/auth/sessions`
/// (backend `handlers::auth::get_user_sessions`). `is_current` is the
/// session backing the caller's current JWT.
export interface SessionInfo {
  /** Stable per-session UUID. The only identifier the API accepts. */
  session_id: string;
  device_name: string | null;
  ip_address: string | null;
  user_agent: string | null;
  location: string | null;
  created_at: string;
  last_active: string;
  expires_at: string;
  is_current: boolean;
}

/// `DELETE /auth/sessions/others` response (backend
/// `handlers::auth::revoke_all_other_sessions`).
export interface RevokeOtherSessionsResult {
  revoked_count?: number;
  /** Nosdesk Cloud only: whether the browsers' remembered sign-ins to the
   *  Nosdesk account were ended too. Absent on self-hosted. */
  remembered_sign_ins_ended?: boolean;
}

export interface AdminSetupRequest {
  name: string;
  email: string;
  password: string;
  /** The workspace's region as the setup form showed it; saved with the
   * admin and confirmed as theirs. */
  regional?: RegionalUpdate;
}

export interface AdminSetupResponse {
  success: boolean;
  message: string;
  user?: User;
}

// Re-export for backwards compatibility
export type { LoginCredentials } from '../types/user';

/// Mirrors `backend::models::LoginResponse`. The token isn't in the
/// body — access + refresh travel via httpOnly cookies. Only the
/// CSRF token is exposed for the frontend to echo on writes.
export interface LoginResponse {
  success: boolean;
  user?: User;
  csrf_token?: string;
  mfa_required?: boolean;
  mfa_setup_required?: boolean;
  passkey_mfa_required?: boolean;
  user_uuid?: string;
  message?: string;
  mfa_backup_code_used?: boolean;
  requires_backup_code_regeneration?: boolean;
  /// Present once when MFA setup completes — show then forget. */
  backup_codes?: string[];
}

// MFA Interfaces
export interface QrMatrix {
  size: number;
  data: boolean[];
}

export interface MFASetupData {
  secret: string;
  qr_code: string;
  backup_codes: string[];
  qr_matrix?: QrMatrix;
}

export interface MFAStatusResponse {
  enabled: boolean;
  has_backup_codes?: boolean;
}

export interface MFAVerifyRequest {
  token: string;
  secret: string;
}

/**
 * MFA enable requests no longer carry the TOTP `secret`: the backend
 * mfa_setup / mfa_setup_login call pins it server-side (Redis cache,
 * 10-minute TTL) keyed by user. Sending it here would let an
 * attacker-with-password substitute their own secret, so the field
 * was removed from the request schema.
 */
export interface MFAEnableRequest {
  token: string;
  password?: string;
}

export interface MFALoginSetupRequest {
  email: string;
  password: string;
}

export interface MFALoginEnableRequest {
  email: string;
  password: string;
  token: string;
  backup_codes: string[];
}

class AuthService {
  private setupStatusCache: {
    data: OnboardingStatus | null;
    timestamp: number;
    ttl: number; // time to live in milliseconds
  } = {
    data: null,
    timestamp: 0,
    ttl: 5 * 60 * 1000 // Cache for 5 minutes
  };
  
  // Security: Prevent multiple simultaneous setup checks
  private setupCheckInProgress: boolean = false;
  private setupCheckPromise: Promise<OnboardingStatus> | null = null;

  /**
   * Check if the system requires initial setup
   * UX ONLY: Caching and deduplication for better user experience
   * NOTE: Backend enforces actual rate limiting for security
   */
  async checkSetupStatus(): Promise<OnboardingStatus> {
    // UX ONLY: Check for valid cached data
    const now = Date.now();
    if (this.setupStatusCache.data &&
        (now - this.setupStatusCache.timestamp) < this.setupStatusCache.ttl) {
      return this.setupStatusCache.data;
    }

    // UX ONLY: Prevent multiple simultaneous setup checks (request deduplication)
    if (this.setupCheckInProgress && this.setupCheckPromise) {
      logger.debug('Setup check already in progress, waiting');
      return this.setupCheckPromise;
    }

    // Set up the promise for this check
    this.setupCheckInProgress = true;
    this.setupCheckPromise = this._performSetupStatusCheck();

    try {
      const result = await this.setupCheckPromise;
      return result;
    } finally {
      this.setupCheckInProgress = false;
      this.setupCheckPromise = null;
    }
  }

  /**
   * Private method to perform the actual setup status check
   * UX ONLY: Separated to prevent race conditions in concurrent requests
   */
  private async _performSetupStatusCheck(): Promise<OnboardingStatus> {
    try {
      const response = await apiClient.get(`/auth/setup/status`, {
        timeout: 10000,
      });

      // Validate response data
      if (!response.data || typeof response.data.requires_setup !== 'boolean') {
        logger.error('Invalid setup status response format');
        throw new Error('Invalid setup status response format');
      }

      // Cache the response (UX ONLY - for performance)
      this.setupStatusCache.data = response.data;
      this.setupStatusCache.timestamp = Date.now();

      logger.debug('Setup status checked', { requiresSetup: response.data.requires_setup, userCount: response.data.user_count });
      return response.data;
    } catch (error) {
      logger.error('Failed to check setup status', { error });

      // UX ONLY: If it's a network error or server error, assume setup is required
      // This ensures new users can still access onboarding even if there are temporary issues
      const axiosError = error as { code?: string; response?: { status?: number } };
      if (axiosError.code === 'NETWORK_ERROR' || axiosError.code === 'ERR_NETWORK' ||
          (axiosError.response?.status !== undefined && axiosError.response.status >= 500)) {
        logger.warn('Network/server error, assuming setup required for safety');
        return {
          requires_setup: true,
          user_count: 0,
          microsoft_auth_enabled: false,
          oidc_enabled: false,
          assumed: true
        };
      }

      throw error;
    }
  }

  /**
   * Setup the initial admin user. Requires the one-shot
   * bootstrap token written to `${UPLOAD_DIR}/bootstrap.token`
   * at first boot (AUD-005).
   */
  async setupInitialAdmin(
    adminData: AdminSetupRequest,
    bootstrapToken: string,
  ): Promise<AdminSetupResponse> {
    try {
      const response = await apiClient.post('/auth/setup/admin', adminData, {
        headers: { 'X-Bootstrap-Token': bootstrapToken },
      });
      return response.data;
    } catch (error) {
      logger.error('Failed to setup initial admin', { error, email: adminData.email });
      throw error;
    }
  }

  /**
   * Login with email and password
   */
  async login(credentials: LoginCredentials): Promise<LoginResponse> {
    try {
      const response = await apiClient.post('/auth/login', credentials);
      return response.data;
    } catch (error) {
      logger.error('Login failed', { error, email: credentials.email });
      throw error;
    }
  }

  /**
   * Get the current authenticated user
   */
  async getCurrentUser(): Promise<any> {
    try {
      const response = await apiClient.get('/auth/me');
      return response.data;
    } catch (error) {
      logger.error('Failed to get current user', { error });
      throw error;
    }
  }

  /**
   * Log out the current user: revokes the session server-side (clears httpOnly
   * cookies on web). When `redirectUri` is passed and the session was
   * established via OIDC, the server returns a front-channel `logoutUrl` (with
   * the session's id_token as `id_token_hint`) that the caller navigates to in
   * order to end the IdP session too. Returns an empty object otherwise.
   */
  async logout(opts?: { redirectUri?: string }): Promise<{ logoutUrl?: string }> {
    try {
      const body = opts?.redirectUri ? { redirect_uri: opts.redirectUri } : {};
      const res = await apiClient.post('/auth/logout', body);
      const logoutUrl = (res.data as { logout_url?: string | null } | undefined)?.logout_url;
      return { logoutUrl: logoutUrl ?? undefined };
    } catch (error) {
      logger.error('Logout failed', { error });
      throw error;
    }
  }

  /**
   * Clear the setup status cache (useful after admin setup completes)
   */
  clearSetupStatusCache(): void {
    this.setupStatusCache.data = null;
    this.setupStatusCache.timestamp = 0;
    logger.debug('Setup status cache cleared');
  }

  /**
   * Change the user's password
   */
  async changePassword(currentPassword: string, newPassword: string): Promise<void> {
    try {
      await apiClient.post('/auth/change-password', {
        current_password: currentPassword,
        new_password: newPassword
      });
    } catch (error) {
      logger.error('Failed to change password', { error });
      throw error;
    }
  }

  /**
   * Get all active sessions for the current user
   */
  async getSessions(): Promise<SessionInfo[]> {
    try {
      const response = await apiClient.get('/auth/sessions');
      return response.data.sessions;
    } catch (error) {
      logger.error('Failed to get sessions', { error });
      throw error;
    }
  }

  /**
   * Revoke a specific session
   */
  async revokeSession(sessionId: string): Promise<void> {
    try {
      await apiClient.delete(`/auth/sessions/${sessionId}`);
    } catch (error) {
      logger.error('Failed to revoke session', { error, sessionId });
      throw error;
    }
  }

  /**
   * Revoke all other sessions (keep current session). The backend
   * requires step-up re-auth: pass the local password or a TOTP/backup
   * code. An empty object is valid only for accounts with neither.
   */
  async revokeAllOtherSessions(
    credential: { password?: string; mfa_code?: string } = {},
  ): Promise<RevokeOtherSessionsResult> {
    try {
      const response = await apiClient.delete<RevokeOtherSessionsResult>('/auth/sessions/others', {
        data: credential,
      });
      return response.data ?? {};
    } catch (error) {
      logger.error('Failed to revoke all other sessions', { error });
      throw error;
    }
  }

  // ===== MFA METHODS =====

  /**
   * Setup MFA for login (unauthenticated - used during login flow)
   */
  async setupMFAForLogin(request: MFALoginSetupRequest): Promise<MFASetupData> {
    try {
      const response = await apiClient.post('/auth/mfa-setup-login', request);
      return response.data;
    } catch (error) {
      logger.error('Failed to setup MFA for login', { error, email: request.email });
      throw error;
    }
  }

  /**
   * Enable MFA during login flow
   */
  async enableMFAForLogin(request: MFALoginEnableRequest): Promise<LoginResponse> {
    try {
      const response = await apiClient.post('/auth/mfa-enable-login', request);
      return response.data;
    } catch (error) {
      logger.error('Failed to enable MFA for login', { error, email: request.email });
      throw error;
    }
  }

  /**
   * Setup MFA for authenticated user
   */
  async setupMFA(): Promise<MFASetupData> {
    try {
      const response = await apiClient.post('/auth/mfa/setup');
      return response.data;
    } catch (error) {
      logger.error('Failed to setup MFA', { error });
      throw error;
    }
  }

  /**
   * Verify MFA token during setup
   */
  async verifyMFA(request: MFAVerifyRequest): Promise<{ valid: boolean }> {
    try {
      const response = await apiClient.post('/auth/mfa/verify-setup', request);
      return { valid: response.data.success === true };
    } catch (error) {
      logger.error('Failed to verify MFA', { error });
      throw error;
    }
  }

  /**
   * Enable MFA for authenticated user
   */
  async enableMFA(request: MFAEnableRequest): Promise<{ success: boolean; backup_codes: string[] }> {
    try {
      const response = await apiClient.post('/auth/mfa/enable', request);
      const data = response.data;
      return { success: data.status === 'success', backup_codes: data.backup_codes || [] };
    } catch (error) {
      logger.error('Failed to enable MFA', { error });
      throw error;
    }
  }

  /**
   * Disable MFA
   */
  async disableMFA(password: string): Promise<{ success: boolean }> {
    try {
      const response = await apiClient.post('/auth/mfa/disable', { password });
      return { success: response.data.status === 'success' };
    } catch (error) {
      logger.error('Failed to disable MFA', { error });
      throw error;
    }
  }

  /**
   * Get MFA status
   */
  async getMFAStatus(): Promise<MFAStatusResponse> {
    try {
      const response = await apiClient.get('/auth/mfa/status');
      return response.data;
    } catch (error) {
      logger.error('Failed to get MFA status', { error });
      throw error;
    }
  }

  /**
   * Regenerate backup codes
   */
  async regenerateBackupCodes(password: string): Promise<{ backup_codes: string[] }> {
    try {
      const response = await apiClient.post('/auth/mfa/regenerate-backup-codes', { password });
      return response.data;
    } catch (error) {
      logger.error('Failed to regenerate backup codes', { error });
      throw error;
    }
  }

  /**
   * Get OAuth auth providers
   */
  async getAuthProviders(): Promise<any[]> {
    try {
      const response = await apiClient.get('/auth/providers');
      return response.data;
    } catch (error) {
      logger.error('Failed to get auth providers', { error });
      throw error;
    }
  }

  /**
   * Connect OAuth provider
   */
  async connectOAuthProvider(
    providerType: string,
    redirectUri?: string,
  ): Promise<{ auth_url?: string }> {
    try {
      // `redirectUri` is the in-app page to come back to with the result;
      // the server keeps only its path and adds the account itself.
      const response = await apiClient.post('/auth/oauth/connect', {
        provider_type: providerType,
        redirect_uri: redirectUri,
      });
      return response.data;
    } catch (error) {
      logger.error('Failed to connect OAuth provider', { error, providerType });
      throw error;
    }
  }

  /**
   * Delete OAuth provider
   */
  async deleteAuthProvider(providerId: string): Promise<void> {
    try {
      await apiClient.delete(`/auth/providers/${providerId}`);
    } catch (error) {
      logger.error('Failed to delete auth provider', { error, providerId });
      throw error;
    }
  }

  /**
   * Get user's connected auth identities
   */
  async getUserAuthIdentities(): Promise<any[]> {
    try {
      const response = await apiClient.get('/users/auth-identities');
      return response.data;
    } catch (error) {
      logger.error('Failed to get user auth identities', { error });
      throw error;
    }
  }

  /**
   * Delete user's auth identity
   */
  async deleteUserAuthIdentity(identityId: number): Promise<void> {
    try {
      await apiClient.delete(`/users/auth-identities/${identityId}`);
    } catch (error) {
      logger.error('Failed to delete user auth identity', { error, identityId });
      throw error;
    }
  }

  /**
   * Request password reset
   */
  async requestPasswordReset(email: string): Promise<{ message: string }> {
    try {
      const response = await apiClient.post('/auth/password-reset/request', { email });
      return response.data;
    } catch (error) {
      logger.error('Failed to request password reset', { error, email });
      throw error;
    }
  }

  /**
   * Complete password reset
   */
  async completePasswordReset(token: string, newPassword: string): Promise<{ message: string }> {
    try {
      const response = await apiClient.post('/auth/password-reset/complete', {
        token,
        new_password: newPassword
      });
      return response.data;
    } catch (error) {
      logger.error('Failed to complete password reset', { error });
      throw error;
    }
  }

  /**
   * Validate invitation token
   */
  async validateInvitation(token: string): Promise<{
    valid: boolean;
    user_email?: string;
    user_name?: string;
    message?: string;
    /** `"guest_ticket"` for public-form submissions, `"invitation"` for admin-sent invites. */
    context?: 'guest_ticket' | 'invitation' | string;
    /** Who sent it and into which workspace; absent on older tokens. */
    invited_by?: string;
    workspace_name?: string;
    /** Why an invalid link is invalid, when known. */
    reason?: 'used' | 'expired';
    /** False for a guest confirmation where no password is set (hosted). */
    password_required?: boolean;
  }> {
    try {
      const response = await apiClient.post('/auth/invitation/validate', { token });
      return response.data;
    } catch (error) {
      logger.error('Failed to validate invitation', { error });
      throw error;
    }
  }

  /**
   * Accept invitation and set password
   */
  async acceptInvitation(token: string, password: string): Promise<{ success: boolean; message: string }> {
    try {
      const response = await apiClient.post('/auth/invitation/accept', {
        token,
        password
      });
      return response.data;
    } catch (error) {
      logger.error('Failed to accept invitation', { error });
      throw error;
    }
  }

  /**
   * Confirm a guest ticket submission without setting a password
   */
  async confirmGuestSubmission(
    token: string,
  ): Promise<{ success: boolean; message: string; redirect_to?: string }> {
    try {
      const response = await apiClient.post('/auth/invitation/confirm-guest', { token });
      return response.data;
    } catch (error) {
      logger.error('Failed to confirm guest submission', { error });
      throw error;
    }
  }

  // Onboarding restore methods removed (AUD-005). Restore now
  // ships via `nosdesk-cli db restore`.
}

export const authService = new AuthService();
export default authService; 