-- Person page (FR-05.4, WBS-5.2). The importer writes people from film credits, which carry no
-- biography or dates; the person page fetches those from TMDB the first time it is opened.
-- NULL: not fetched yet. Set once; a later opening does not call TMDB again.
ALTER TABLE catalog.people ADD COLUMN details_fetched_at timestamptz;
