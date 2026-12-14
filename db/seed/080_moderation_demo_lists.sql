-- Demo word lists and a blocked domain (W-MOD-06, W-MOD-07). DEVELOPMENT ONLY.
-- The API reads them at startup. "bet now" and "bedava bilet" are refused, the others are
-- flagged and queued; links to tix-free.example and its subdomains are refused.

INSERT INTO moderation.word_entries (id, list, word, word_key, action, added_by_name) VALUES
    ('01900000-0000-7000-8000-00000000a001', 'en', 'casino', 'casino', 'flag', 'seed'),
    ('01900000-0000-7000-8000-00000000a002', 'en', 'free tickets', 'free tickets', 'flag', 'seed'),
    ('01900000-0000-7000-8000-00000000a003', 'en', 'bet now', 'bet now', 'block', 'seed'),
    ('01900000-0000-7000-8000-00000000a004', 'tr', 'kumar', 'kumar', 'flag', 'seed'),
    ('01900000-0000-7000-8000-00000000a005', 'tr', 'bedava bilet', 'bedava bilet', 'block', 'seed');

INSERT INTO moderation.blocked_domains (domain, added_by_name) VALUES
    ('tix-free.example', 'seed');
