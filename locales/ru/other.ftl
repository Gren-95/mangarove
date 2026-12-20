# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] Нет главы { $first }
   *[other] Нет глав с { $first } по { $last }
}

## Saved searches, under Browse

other-search-needs-name = У сохранённого поиска должно быть название
other-searches-at-most = Можно сохранить не больше { $most } поисков
