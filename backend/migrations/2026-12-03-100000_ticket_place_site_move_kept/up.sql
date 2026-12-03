-- "Keep" on a ticket whose site has moved (location 1.2, P12).
--
-- When a site's address changes, each open ticket there asks whether to
-- follow: Update copies the site again, Keep leaves the copy as it is. The
-- answer Keep is the ticket's, so every agent stops being asked, not the
-- one browser that answered. The column holds the date of the move that was
-- kept (the site's `address_changed_at` as read with the answer), so a
-- later move has a later date and asks again. Any new copy clears it.
ALTER TABLE public.ticket_places ADD COLUMN site_move_kept_at timestamptz;
