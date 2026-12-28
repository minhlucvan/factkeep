-- The pages with all words, the best first. ?1 to ?3 ask in the title, in the title and the address, and anywhere.
WITH hits (id, place) AS (
    SELECT rowid, 0 FROM words WHERE words MATCH ?1
    UNION ALL SELECT rowid, 1 FROM words WHERE words MATCH ?2
    UNION ALL SELECT rowid, 2 FROM words WHERE words MATCH ?3
),
best AS (SELECT id, min(place) AS place FROM hits GROUP BY id),
ranked AS (
    SELECT
        place,
        -- An approval holds for the version that a person saw, while its sources still say the same.
        yes IS NULL OR json_extract(yes, '$.version') <> version
            OR EXISTS (SELECT 1 FROM rests WHERE thing = things.id AND moved) AS is_open,
        title, key,
        -- Of all of them, also of those before this part.
        count(*) OVER () AS total
    FROM best JOIN things USING (id)
)
SELECT place, is_open, title, key, total FROM ranked
WHERE ?4 IS NULL OR (place, is_open, title, key) > (?4, ?5, ?6, ?7)
ORDER BY place, is_open, title, key LIMIT ?8
