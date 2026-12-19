# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Signing in
tracking-signing-in = Signing in…
tracking-trackers = Trackers
tracking-settings-intro = Keeps your reading lists on these sites up to date as you read. Link a title to them on its page, under Other.
tracking-no-tracker-list = Suwayomi did not say which trackers it has. Try again later.
tracking-none = This Suwayomi has no trackers.
tracking-expired = The sign in has expired. Sign in again.
tracking-signed-in = Signed in
tracking-not-signed-in = Not signed in
tracking-sign-out = Sign out
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Sign in on { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Name
tracking-name-on = Name on { $tracker }
tracking-password = Password
tracking-password-on = Password on { $tracker }
tracking-sign-in = Sign in
tracking-kept-by-suwayomi = Names, passwords and sign ins go to Suwayomi, which keeps them. Mangarove does not.
tracking-sign-in-refused = The tracker did not accept the sign in
tracking-password-refused = The tracker did not accept the name or password

## A title's links, on its page under Other

tracking-heading = Tracking
tracking-not-reached = That did not reach the tracker. Try again later.
tracking-no-records = Suwayomi did not say what is tracked. Try again later.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Keep your reading list on AniList and other sites up to date: sign in to them in { $link }.
tracking-sign-in-first-link = Settings, under Trackers
tracking-find-on = Find on { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, chapter { $chapter }
tracking-summary-of = { $status }, chapter { $chapter } of { $total }
tracking-summary-score = { $status }, chapter { $chapter }, score { $score }
tracking-summary-of-score = { $status }, chapter { $chapter } of { $total }, score { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = The sign in to { $tracker } has expired, so progress waits. { $link }.
tracking-sign-in-again = Sign in again
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Not signed in to { $tracker }, so progress waits. { $link }.
tracking-behind = Read here up to chapter { $chapter }, but { $tracker } did not take it yet.
tracking-send-now = Send now
# The tracker has more chapters read than are read here.
tracking-ahead = { $tracker } is further, at chapter { $chapter }.
tracking-take-over = Mark them read here
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Marks chapter { $first } read here.
   *[other] Marks { $count } chapters read here, chapters { $first } to { $last }.
}
tracking-change = Change
tracking-status = Status
tracking-last-chapter = Last chapter read
tracking-score = Score
# No score given.
tracking-score-none = None
# Dates of reading.
tracking-started = Started
tracking-finished = Finished
tracking-private-on = Private on { $tracker }
tracking-save = Save
tracking-read-again = Read again from { $tracker }
tracking-unlink = Unlink

## Finding a title on a tracker

tracking-find = Find
tracking-keep-private = Keep it private on { $tracker }
tracking-no-answer = { $tracker } did not answer. Try again later.
tracking-nothing-found = Nothing found. Try another name.
tracking-pick = Pick the one that is this title. Nothing is linked until you do.
tracking-best-match = Best match
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } chapter
   *[other] { $count } chapters
}
tracking-see-on = See it on { $tracker }
tracking-link = Link

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Sequel
anilist-relation-prequel = Prequel
anilist-relation-parent = Main story
anilist-relation-side-story = Side story
anilist-relation-spin-off = Spin off
anilist-relation-alternative = Another version
anilist-relation-character = Same characters
anilist-relation-summary = Summary
anilist-relation-compilation = Collection
anilist-relation-contains = Part of it
anilist-relation-source = Based on
anilist-relation-adaptation = Adaptation
anilist-relation-other = Related
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = finished
anilist-status-releasing = still coming out
anilist-status-not-yet-released = not out yet
anilist-status-cancelled = cancelled
anilist-status-hiatus = on a break
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Finished
anilist-status-releasing-alone = Still coming out
anilist-status-not-yet-released-alone = Not out yet
anilist-status-cancelled-alone = Cancelled
anilist-status-hiatus-alone = On a break
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Novel
anilist-kind-one-shot = One shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Manga
