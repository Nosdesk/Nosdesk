-- How a comment was made when its author didn't write it in the app
-- themselves: 'mcp' for one an AI agent posted with the author's token. Null
-- is the ordinary case. Stored on the comment because the change history that
-- also records it (sync_actions.actor_ref) is pruned, and a note an agent
-- wrote must say so for as long as the note is there. The token itself stays
-- in the history only.
ALTER TABLE public.comments
    ADD COLUMN via varchar(16)
        CONSTRAINT comments_via_check CHECK (via IN ('mcp'));

INSERT INTO public.data_class_column_entries (table_name, column_name, class) VALUES
    ('comments', 'via', 'content');
