-- SEC-REC-03: a declined match request the sender withdraws. The row stays, so the 30-day wait
-- after a decline still applies, but the sender no longer sees it: it is gone from "Sent", and
-- the button offers a new request, exactly as after withdrawing a pending request. Only a
-- declined request is ever marked; a pending one is deleted on withdrawal.
ALTER TABLE recommender.match_requests ADD COLUMN withdrawn_at timestamptz;

ALTER TABLE recommender.match_requests
    ADD CONSTRAINT match_requests_withdrawn_only_when_declined
    CHECK (withdrawn_at IS NULL OR declined_at IS NOT NULL);
