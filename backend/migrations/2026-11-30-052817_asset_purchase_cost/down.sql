ALTER TABLE public.assets DROP CONSTRAINT IF EXISTS assets_purchase_cost_check;
ALTER TABLE public.assets DROP COLUMN IF EXISTS purchase_cost_currency;
ALTER TABLE public.assets DROP COLUMN IF EXISTS purchase_cost_minor;
