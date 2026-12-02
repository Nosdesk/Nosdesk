-- The stand-in spans' sync aggregate (location 1.2, P9). Alone in its
-- migration: the value is only added here and first used by a runtime emit.
ALTER TYPE public.sync_aggregate ADD VALUE IF NOT EXISTS 'asset_standin';
