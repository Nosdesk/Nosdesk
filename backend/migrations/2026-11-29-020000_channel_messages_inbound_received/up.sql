-- Support's channels read (support/channels) reports each channel's last
-- inbound message (max received_at per channel). This keeps that a short index scan however
-- much mail a channel has carried.
CREATE INDEX IF NOT EXISTS channel_messages_inbound_received
    ON public.channel_messages (channel_id, received_at DESC)
    WHERE direction = 'inbound';
