import { describe, expect, it } from 'vitest';
import { mcpLevelFor, tokenScopes } from '../apiTokenScopes';

const off = { enabled: false, level: null };
const on = { enabled: true, level: null };

describe('tokenScopes', () => {
  it('adds no MCP scope while the checkbox is unticked', () => {
    expect(tokenScopes('full', [], off)).toEqual(['full']);
    expect(tokenScopes('read', [], off)).toEqual(['*:read']);
    expect(tokenScopes('custom', ['tickets:write'], off)).toEqual(['tickets:write']);
    // The level is ignored until the box is ticked.
    expect(tokenScopes('full', [], { enabled: false, level: 'write' })).toEqual(['full']);
  });

  it('follows the API access level when ticked', () => {
    expect(tokenScopes('full', [], on)).toEqual(['full', 'mcp:write']);
    expect(tokenScopes('read', [], on)).toEqual(['*:read', 'mcp:read']);
    expect(tokenScopes('custom', ['tickets:read'], on)).toEqual(['tickets:read', 'mcp:write']);
  });

  it('takes an explicit read or write pick over the default', () => {
    expect(tokenScopes('full', [], { enabled: true, level: 'read' })).toEqual(['full', 'mcp:read']);
    expect(tokenScopes('read', [], { enabled: true, level: 'write' })).toEqual([
      '*:read',
      'mcp:write',
    ]);
  });

  it('makes an MCP only custom token', () => {
    expect(tokenScopes('custom', [], on)).toEqual(['mcp:write']);
  });

  it('defaults read for read-only and write otherwise', () => {
    expect(mcpLevelFor('read', on)).toBe('read');
    expect(mcpLevelFor('full', on)).toBe('write');
    expect(mcpLevelFor('custom', on)).toBe('write');
  });
});
