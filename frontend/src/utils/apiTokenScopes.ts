// Scope strings for a new API token, from the create modal's choices.
// Mirrors backend utils/scopes.rs VALID_TOKEN_SCOPES.
//
// API access and MCP access are separate permissions: no API access level
// includes MCP, so the MCP checkbox adds `mcp:read` or `mcp:write` beside
// whichever access level is chosen.

export type AccessLevel = 'full' | 'read' | 'custom';
export type McpLevel = 'read' | 'write';

export interface McpChoice {
  /** The MCP access checkbox. */
  enabled: boolean;
  /** An explicit Read or Write pick; null follows the API access level. */
  level: McpLevel | null;
}

/** The MCP level a ticked checkbox grants: the explicit pick, else read for
 *  a read-only token and write otherwise. */
export function mcpLevelFor(access: AccessLevel, choice: McpChoice): McpLevel {
  return choice.level ?? (access === 'read' ? 'read' : 'write');
}

/** The scope strings to mint. `custom` is the per-area selection. */
export function tokenScopes(access: AccessLevel, custom: string[], mcp: McpChoice): string[] {
  const api = access === 'full' ? ['full'] : access === 'read' ? ['*:read'] : custom;
  return mcp.enabled ? [...api, `mcp:${mcpLevelFor(access, mcp)}`] : [...api];
}
