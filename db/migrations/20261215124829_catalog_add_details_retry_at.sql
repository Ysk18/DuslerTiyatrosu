-- A film's details or a person's biography are fetched from TMDB when the page is opened
-- (FR-05.14). After a failed fetch the page does not ask TMDB again before this time, so one
-- film TMDB cannot answer for does not use up the shared fetch budget (SR-11, SEC-CAT-01).
-- NULL: no fetch failed yet.
ALTER TABLE catalog.films ADD COLUMN details_retry_at timestamptz;
ALTER TABLE catalog.people ADD COLUMN details_retry_at timestamptz;
