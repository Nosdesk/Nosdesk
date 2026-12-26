/**
 * How a person's change was made when they didn't make it in the app
 * themselves: `mcp` for an AI agent using their token. The server works it
 * out (`sync::actor::ActorVia`); clients show it and never parse `actor_ref`.
 */
export type ActorVia = 'mcp'
