CREATE TABLE requests_new (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider    TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    title       TEXT NOT NULL,
    year        INTEGER,
    poster      TEXT,
    overview    TEXT,
    library     TEXT,
    state       TEXT NOT NULL DEFAULT 'pending',
    series_id   INTEGER REFERENCES series(id) ON DELETE SET NULL,
    note        TEXT,
    created_at  INTEGER NOT NULL,
    decided_at  INTEGER,
    decided_by  INTEGER REFERENCES users(id) ON DELETE SET NULL,
    kind        TEXT NOT NULL DEFAULT 'show' CHECK (kind IN ('show', 'movie'))
);

INSERT INTO requests_new (
    id, user_id, provider, provider_id, title, year, poster, overview, library,
    state, series_id, note, created_at, decided_at, decided_by, kind
)
SELECT id, user_id, provider, provider_id, title, year, poster, overview, library,
       state, series_id, note, created_at, decided_at, decided_by, kind
FROM requests;

DROP TABLE requests;
ALTER TABLE requests_new RENAME TO requests;
CREATE INDEX requests_by_title ON requests(provider, kind, provider_id, state);
