# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Chapter { $first } is missing
   *[other] Chapters { $first } to { $last } are missing
}

## Saved searches, under Browse

other-search-needs-name = A saved search needs a name
other-searches-at-most = At most { $most } searches can be saved
