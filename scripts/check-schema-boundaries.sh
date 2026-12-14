#!/usr/bin/env bash
# Fails when an area crate's SQL (src/store.rs or src/store/) names another area's schema.
# Each crate owns exactly one schema; other areas' data is reached through their service.
set -euo pipefail

schemas=(identity catalog profile moderation recommender notification chat screenings)
status=0

for crate in "${schemas[@]}"; do
  files=()
  [[ -f "crates/$crate/src/store.rs" ]] && files+=("crates/$crate/src/store.rs")
  [[ -d "crates/$crate/src/store" ]] && files+=("crates/$crate/src/store")
  [[ ${#files[@]} -eq 0 ]] && continue

  for other in "${schemas[@]}"; do
    [[ "$other" == "$crate" ]] && continue
    # Foreign keys to the two shared reference tables are allowed.
    if grep -rnE "\b$other\.[a-z_]+" "${files[@]}" \
      | grep -vE "REFERENCES +(identity\.users|catalog\.films)\b"; then
      echo "::error::crates/$crate queries the '$other' schema; call the $other service instead."
      status=1
    fi
  done
done

exit $status
