# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Peatükk { $first } puudub
   *[other] Peatükid { $first } kuni { $last } puuduvad
}

## Saved searches, under Browse

other-search-needs-name = Salvestatud otsingul peab olema nimi
other-searches-at-most = Salvestada saab kõige rohkem { $most } otsingut
