# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [1] { $first }화가 없어요
   *[other] { $first }화부터 { $last }화까지 없어요
}

## Saved searches, under Browse

other-search-needs-name = 저장한 검색에는 이름이 필요해요
other-searches-at-most = 검색은 최대 { $most }개까지 저장할 수 있어요
