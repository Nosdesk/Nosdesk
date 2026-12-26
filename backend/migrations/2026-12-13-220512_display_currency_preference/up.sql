-- The currency a person reads totals in. Null follows the workspace's
-- currency. It changes how amounts are shown, never the currency a new
-- amount is entered in or stored.
ALTER TABLE public.user_preferences
    ADD COLUMN currency_code char(3)
        CONSTRAINT user_preferences_currency_code_check
        CHECK (currency_code ~ '^[A-Z]{3}$');

INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('user_preferences', 'currency_code', 'identity');
