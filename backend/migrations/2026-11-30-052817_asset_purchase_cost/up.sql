-- An asset's purchase cost (asset foundations B6): what was paid for it,
-- beside its purchase date, in minor units with an ISO 4217 code, as an
-- asset record keeps its cost. On a stock-tracked asset (`quantity` set)
-- it is the cost of one unit.
--
-- Staff only: every place an asset leaves the server for anyone else
-- leaves it out. The pair is set and cleared together.
--
-- Adding nullable columns without a default rewrites no rows, so no audit
-- trigger fires and nothing is backfilled.

ALTER TABLE public.assets
    ADD COLUMN purchase_cost_minor bigint
        CONSTRAINT assets_purchase_cost_minor_check CHECK (purchase_cost_minor >= 0),
    ADD COLUMN purchase_cost_currency char(3)
        CONSTRAINT assets_purchase_cost_currency_check CHECK (purchase_cost_currency ~ '^[A-Z]{3}$'),
    ADD CONSTRAINT assets_purchase_cost_check
        CHECK ((purchase_cost_minor IS NULL) = (purchase_cost_currency IS NULL));

DO $$
BEGIN
    RAISE NOTICE 'asset purchase cost: added purchase_cost_minor and purchase_cost_currency to assets, no rows changed';
END $$;
