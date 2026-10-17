# Seed data

`*.sql` files in this folder are loaded in alphabetical order by `yarn db:reset` (after all
migrations), so every developer gets the same sample data.

Name files with a numeric prefix, e.g. `010_users.sql`, `020_films.sql`.
