"""A stand-in for the Suwayomi API with made-up data, for the browser tests and screenshots.

It answers the GraphQL queries and page requests Mangarove makes, and keeps state: reading,
bookmarks, categories, the library and downloads change as they would in Suwayomi. Standard
library only.

    python3 mock_suwayomi.py [port]

Test hooks (not part of Suwayomi):
    POST /__reset            back to the starting data
    POST /__hook/<name>      a webhook receiver; GET /__hooks lists what arrived
    /telegram/bot<token>/... a stand-in for the Telegram API; POST /__telegram writes to the bot,
                             GET /__telegram shows what it sent
    POST /__control {..}     faults, merged into the current ones:
        "down": true                  every request fails at once
        "fail_pages": {"<id>": "msg"} that chapter does not open, with that message
        "slow_writes": 0.6            changes answer after this many seconds
        "update_fails": ["<pkg>"]     updating these extensions fails
        "install_fails": ["<pkg>"]    installing these fails too (org.example.broken always does)
        "many_extensions": true       the repository offers 1500 more extensions
        "new_filters": true           sources have other filters, as after an update
        "empty_library": true         nothing is in the library, as on a first start
        "no_sources": true            no source is installed
        "new_chapters": [<title id>]  a new chapter comes in for each of these titles
        "many_titles": <n>            n more titles in the library, one unread chapter each
        "replace": [<chapter id>]     the same, but the old chapter is forgotten entirely
        "renumber": [<chapter id>]    the source renumbered these: each leaves its title's list, and a
                                      new chapter with the same number takes its place
        "fail_refresh": [<title id>]  asking these titles' source for new details fails
        "fresh": [<title id>]         these only have a name so far, as fresh from a source's results,
                                      until their source is asked (fetchMangaAndChapters)
        "refresh_delay": <seconds>    asking a source for a title's details takes this long
        "pages_delay": <seconds>      asking a source for a chapter's page list takes this long
        "endless": "<source id>"      that source has no last page: 20 made-up titles on each
        "stuck_check": <title id>     a check that stays at 7 of 10, checking that title forever
        "filters_delay": <seconds>    asking a source for its filters takes this long
        "fail_downloads": [<chapter id>] these downloads fail (state ERROR, with tries)
        "source_faults": {"<source id>": "slow" | "fail" | "fail_once" | "code"}
                                      how a source answers its lists (slow: after 10.5 s)
        "new_covers": [<title id>]    the source has a new cover for these, given when the title's
                                      details are fetched again
        "failed_check": [<title id>]  these titles failed in the last check for new chapters
    POST /__extensions [..]  replace the installed extensions (what the repository offers stays)
    GET  /__log              the changes made since the last reset, oldest first
"""
import gzip, json, random, re, struct, sys, threading, time, urllib.parse, zlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import mock_oidc  # a stand-in identity provider at /oidc (tests/mock_oidc.py)

NOW = int(time.time())
DAY = 86400
SOURCES = [
    {"id": "1001", "displayName": "Harbor Comics", "name": "Harbor Comics", "lang": "en", "supportsLatest": True, "pkg": "org.example.harbor"},
    {"id": "1002", "displayName": "Lantern Scans", "name": "Lantern Scans", "lang": "en", "supportsLatest": False, "pkg": "org.example.lantern"},
]
REPO = "https://example.org/repo/index.min.json"
# What the repository offers besides the installed ones: (pkg, name, lang, content warning, its sources' languages)
OFFERED = [
    ("org.example.kettle", "Kettle Comics", "en", "SAFE", ["en"]),
    ("org.example.atlas", "Atlas Reader", "all", "MIXED", ["en", "es", "fr", "de"]),
    ("org.example.nightshelf", "Night Shelf", "en", "NSFW", ["en"]),
    ("org.example.fjord", "Fjord Scans", "es", "SAFE", ["es"]),
    ("org.example.broken", "Broken Bridge", "en", "SAFE", ["en"]),  # never installs
]


def harbor_preferences():
    """Settings of the first source, one of each kind Suwayomi has."""
    common = {"summary": None, "visible": True, "enabled": True}
    return [
        common | {"__typename": "SwitchPreference", "key": "hide_empty", "title": "Hide titles without chapters", "currentValue": False, "default": False},
        common | {"__typename": "ListPreference", "key": "server", "title": "Image server", "summary": "Where pages are loaded from",
                  "currentValue": "main", "default": "main", "entries": ["Main", "Backup"], "entryValues": ["main", "backup"]},
        common | {"__typename": "EditTextPreference", "key": "hidden", "title": "Never shown", "visible": False, "currentValue": "", "default": "",
                  "dialogTitle": None, "dialogMessage": None, "text": ""},
        common | {"__typename": "EditTextPreference", "key": "address", "title": "Site address", "currentValue": "https://example.com",
                  "default": "https://example.com", "dialogTitle": None, "dialogMessage": None, "text": ""},
        common | {"__typename": "MultiSelectListPreference", "key": "genres", "title": "Hidden genres", "currentValue": [], "default": [],
                  "entries": ["Horror", "Sports"], "entryValues": ["horror", "sports"], "dialogTitle": None, "dialogMessage": None},
    ]


def offered_extension(pkg, name, lang, warning, installed=False, store=REPO):
    return {"pkgName": pkg, "name": name, "versionName": "1.4.2", "hasUpdate": False, "isObsolete": False, "isInstalled": installed,
            "lang": lang, "contentWarning": warning, "storeIndexUrl": store}


def sources_of(pkg, name, langs):
    """The sources an extension holds, one per language."""
    number = sum(ord(c) for c in pkg) * 10
    return [{"id": str(number + i), "displayName": name if len(langs) == 1 else f"{name} ({lang})", "name": name, "lang": lang,
             "supportsLatest": True, "pkg": pkg, "meta": [], "isConfigurable": False, "preferences": []} for i, lang in enumerate(langs)]
GENRES = ["Action", "Adventure", "Comedy", "Drama", "Fantasy", "Mystery", "Romance", "Sci-Fi", "Slice of Life", "Sports",
          "Horror", "Historical", "School Life", "Supernatural", "Cooking", "Music"]
FIRST = ["The Quiet", "Paper Moon", "Last Train to", "Copper", "Seven Lanterns of", "Midnight", "Glass", "The Lighthouse",
         "Northern", "Small", "Velvet", "Hollow", "The Clockmaker of", "Saltwater", "Ember", "Winter"]
SECOND = ["Courier", "Garden", "Harbor", "Orchard", "Archive", "Bakery", "Detective", "Kingdom", "Sky", "Library",
          "Station", "Atlas", "Workshop", "River", "Market", "Observatory"]
AUTHORS = ["Mira Tanaka", "Leo Brandt", "Ana Sousa", "Kenji Arai", "Iris Novak", "Tomas Lind", "Yuna Park", "Sam Ortiz"]

# Titles with a role in the tests; tests/browser/fixtures.py names the same numbers.
LONG_STRIP, MIXED, BIG, MANY_TAGS, NO_TAGS, SPARE, DUPLICATE_NUMBERS, BORDERED = 1, 2, 3, 4, 5, 6, 7, 8
ODD_NAME = 12     # a title whose name needs escaping
WEEKLY = 11       # a title whose chapters come out every week, the last one a week ago
# More titles for the calendar: weekly on another day, every two weeks, roughly weekly, and late.
RHYTHMS = {15: (7, 3, 0), 19: (14, 5, 0), 23: (7, 2, 1), 16: (7, 11, 0), 24: (7, 6, 0)}
IN_LIBRARY = 40   # titles 1..40 are in the library, 41..55 only in the sources
# Titles of the first source with a copy in the second one, to move them there.
COPIES = [(60, 10, 0, None), (61, 11, 5, None), (62, 13, -2, None), (63, 14, 0, None), (64, 14, 9, "Someone Else")]
# Titles in the library twice: (title, the one it repeats, how its name differs, its author or None for the same)
# Titles with notes between chapters (tests/browser/test_notes.py): a teaser as chapter 0, a short
# break notice, a long side story; and a prologue as chapter 0, with a break notice as the newest.
NOTES, NOTES_NEWEST = 35, 36
TWICE = [(38, 26, "{}", None), (39, 27, "{} (Official)", None), (37, 29, "{}", "Someone Else")]


def build():
    rng = random.Random(42)
    categories = [{"id": i, "name": name, "order": i, "meta": [], "includeInUpdate": "UNSET", "includeInDownload": "UNSET"}
                  for i, name in enumerate(["Default", "Reading", "Finished", "Later"])]
    mangas, chapters = {}, {}
    for mid in range(1, 56):
        title = f"{FIRST[(mid * 7) % len(FIRST)]} {SECOND[(mid * 5) % len(SECOND)]}"
        if mid > 16:
            title += f" {['II', 'Returns', 'Stories', 'Zero', 'Remix'][mid % 5]}"
        twice = next((t for t in TWICE if t[0] == mid), None)
        if twice:
            title = twice[2].format(mangas[twice[1]]["title"])
        if mid == ODD_NAME:
            title = 'Fish & Chips <Deluxe> "Edition"'  # for escaping
        count = {LONG_STRIP: 3, MIXED: 90, BIG: 1200, SPARE: 8, DUPLICATE_NUMBERS: 6}.get(mid, rng.randint(3, 40))
        genre = rng.sample(GENRES, rng.randint(2, 5))
        if mid == MANY_TAGS:
            genre = GENRES[:13]
        if mid == NO_TAGS:
            genre = []
        source = SOURCES[0] if mid % 3 else SOURCES[1]
        in_library = mid <= IN_LIBRARY
        added = NOW - (60 - mid) * DAY * 3
        manga = {
            "id": mid, "title": title, "author": (twice and (twice[3] or mangas[twice[1]]["author"])) or AUTHORS[mid % len(AUTHORS)], "artist": None,
            "description": f"A made-up story for testing, number {mid}.\nIt has a second line, and a third.\nNothing here is real.",
            "genre": genre, "status": ["ONGOING", "COMPLETED", "ON_HIATUS", "ONGOING"][mid % 4],
            "realUrl": f"https://example.com/title/{mid}", "inLibrary": in_library, "initialized": True,
            "inLibraryAt": str(added if in_library else 0), "meta": [], "sourceId": source["id"],
            "categories": [] if not in_library else ([1] if mid % 4 == 1 else [2] if mid % 4 == 2 else []),
        }
        if mid == NO_TAGS:
            manga["realUrl"] = "javascript:alert(1)"  # a source that gives no web address
        mangas[mid] = manga
        read_upto = {LONG_STRIP: 0, MIXED: 30, BIG: 1200, SPARE: 0}.get(mid, rng.randint(0, count))
        for n in range(1, count + 1):
            cid = mid * 10000 + n
            number = float(n)
            if mid == DUPLICATE_NUMBERS and n in (3, 4):
                number = 3.0  # two groups released chapter 3
            uploaded = added + n * DAY // 2
            if mid == WEEKLY:
                uploaded = NOW - (count - n + 1) * 7 * DAY
            elif mid in RHYTHMS:
                # (gap in days, days since the last one, how much each gap wanders)
                gap, since, wander = RHYTHMS[mid]
                back = count - n
                uploaded = NOW - (since + back * gap + (back * 7919 % (2 * wander + 1) - wander if wander and back else 0)) * DAY
            # The last three of each title came in one check, as Suwayomi stamps them.
            fetched = added + 60 if n < count - 2 or mid > 20 else NOW - mid * 600
            chapters[cid] = {
                "id": cid, "mangaId": mid, "name": f"Chapter {n if mid != DUPLICATE_NUMBERS else number:g}", "chapterNumber": number,
                "sourceOrder": n, "isRead": n <= read_upto, "isDownloaded": mid == MIXED and n % 7 == 0,
                "isBookmarked": mid == MIXED and n in (12, 40), "lastPageRead": 0,
                "scanlator": (["Team Tide", "Night Owls"][n % 2]) if mid in (MIXED, DUPLICATE_NUMBERS) else None,
                "uploadDate": str(uploaded * 1000), "fetchedAt": str(fetched),
                "lastReadAt": str(NOW - (count - n) * 1800 - mid * 60) if n <= read_upto else "0",
                "pages": 3 if mid == LONG_STRIP else 5,
            }
    # Copies in the other source, for moving many titles: (copy, original, chapters compared to it, author)
    # (number, name, pages, read) in reading order
    shaped = {
        NOTES: [(0, "Teaser", 1, False), (1, "Chapter 1", 5, True), (2, "Chapter 2", 5, True), (2.5, "Hiatus notice", 2, False),
                (3, "Chapter 3", 5, True), (3.5, "Side story: Summer", 18, False), (4, "Chapter 4", 5, False), (5, "Chapter 5", 5, False)],
        NOTES_NEWEST: [(0, "Prologue", 12, False), (1, "Chapter 1", 5, False), (2, "Chapter 2", 5, False), (2.5, "Break notice", 1, False)],
    }
    for mid, rows in shaped.items():
        for cid in [c for c in chapters if chapters[c]["mangaId"] == mid]:
            del chapters[cid]
        added = int(mangas[mid]["inLibraryAt"])
        for order, (number, name, pages, read) in enumerate(rows, 1):
            cid = mid * 10000 + order
            chapters[cid] = {"id": cid, "mangaId": mid, "name": name, "chapterNumber": float(number), "sourceOrder": order, "isRead": read,
                             "isDownloaded": False, "isBookmarked": False, "lastPageRead": 0, "scanlator": None,
                             "uploadDate": str((added + order * DAY) * 1000), "fetchedAt": str(added + 60),
                             "lastReadAt": str(NOW - (20 - order) * 3600) if read else "0", "pages": pages}
        mangas[mid]["status"] = "ONGOING"
    for copy, original, extra, author in COPIES:
        base = mangas[original]
        mangas[copy] = dict(base, id=copy, sourceId=SOURCES[1]["id"], inLibrary=False, inLibraryAt="0", categories=[], meta=[],
                            author=author or base["author"], realUrl=f"https://example.com/title/{copy}")
        count = len([c for c in chapters.values() if c["mangaId"] == original]) + extra
        for n in range(1, count + 1):
            cid = copy * 10000 + n
            chapters[cid] = {"id": cid, "mangaId": copy, "name": f"Chapter {n}", "chapterNumber": float(n), "sourceOrder": n, "isRead": False,
                             "isDownloaded": False, "isBookmarked": False, "lastPageRead": 0, "scanlator": None,
                             "uploadDate": str((NOW - DAY) * 1000), "fetchedAt": str(NOW - DAY), "lastReadAt": "0", "pages": 5}
    extensions = [offered_extension(s["pkg"], s["name"], "en", "SAFE", installed=True) for s in SOURCES]
    extensions += [offered_extension(pkg, name, lang, warning) for pkg, name, lang, warning, _ in OFFERED]
    sources = [dict(x, meta=[], isConfigurable=x["id"] == "1001", preferences=harbor_preferences() if x["id"] == "1001" else []) for x in SOURCES]
    return {"mangas": mangas, "chapters": chapters, "categories": categories, "extensions": extensions, "sources": sources,
            "stores": [{"name": "Example Repository", "indexUrl": REPO}],
            "downloads": [], "downloader": "STARTED", "log": [], "faults": {},
            "check": {"running": False, "finished": 0, "total": 0, "last": NOW - 3600, "updates": []},
            "settings": {"globalUpdateInterval": 12.0, "excludeCompleted": True, "excludeNotStarted": True,
                         "excludeEntryWithUnreadChapters": False, "autoDownloadNewChapters": False},
            "global_meta": {},
            # Backups: files made (name -> bytes), files sent in requests, restores under way, and
            # how often each title's cover changed at its source.
            "backups": {}, "files": {}, "restores": {}, "covers": {},
            # Made-up trackers (tests/browser/test_tracking.py): their sign ins, the titles' links
            # here, what each has on its list ("<tracker>:<remote id>"), progress sent, and those
            # that do not answer.
            "trackers": made_up_trackers(), "tracks": {}, "remote": {}, "sent": [], "trackers_down": []}


def made_up_trackers():
    statuses = lambda names: [{"value": i + 1, "name": n} for i, n in enumerate(names)]
    common = {"isLoggedIn": False, "isTokenExpired": False}
    return [
        common | {"id": 1, "name": "Tracklist", "authUrl": "https://tracklist.example/oauth/authorize?client_id=mock&response_type=token",
                  "supportsTrackDeletion": True, "supportsReadingDates": True, "supportsPrivateTracking": True,
                  "statuses": statuses(["Reading", "Completed", "On hold", "Dropped", "Plan to read", "Rereading"]),
                  "scores": [""] + [str(n) for n in range(1, 11)]},
        common | {"id": 2, "name": "Readlog", "authUrl": None,
                  "supportsTrackDeletion": False, "supportsReadingDates": False, "supportsPrivateTracking": False,
                  "statuses": statuses(["Reading", "Complete", "Paused"]), "scores": [str(n) for n in range(0, 6)]},
    ]


def tracker_of(tid):
    return next((t for t in STATE["trackers"] if t["id"] == tid), None)


def remote_of(tid, rid):
    """What a tracker has on its list for a title, made when first asked."""
    key = f"{tid}:{rid}"
    if key not in STATE["remote"]:
        mid = int(rid) % 1000
        m = STATE["mangas"].get(mid, {"title": "Unknown"})
        novel = int(rid) // 1000 in (5, 6)
        STATE["remote"][key] = {"title": m["title"] + (" (Novel)" if novel else ""), "lastChapterRead": 0.0, "status": 5, "score": "",
                                "startDate": "0", "finishDate": "0", "private": False, "total": len(chapters_of(mid)) if mid in STATE["mangas"] else 0}
    return STATE["remote"][key]


def record_obj(r):
    tracker = tracker_of(r["trackerId"])
    shown = r["score"] or ("0" if tracker["scores"][0] == "0" else "")
    return {k: r[k] for k in ("id", "mangaId", "trackerId", "remoteId", "title", "lastChapterRead", "status", "startDate", "finishDate", "private")} | {
        "totalChapters": r["total"], "displayScore": shown, "remoteUrl": f"https://{tracker['name'].lower()}.example/manga/{r['remoteId']}"}


def last_read_here(mid):
    return max((c["chapterNumber"] for c in chapters_of(mid) if c["isRead"] and c["chapterNumber"] > 0), default=0.0)


def take_remote(r):
    """A link as its tracker has it."""
    remote = remote_of(r["trackerId"], r["remoteId"])
    r.update({k: remote[k] for k in ("title", "lastChapterRead", "status", "score", "startDate", "finishDate", "private", "total")})


def send_remote(r):
    remote = remote_of(r["trackerId"], r["remoteId"])
    remote.update({k: r[k] for k in ("lastChapterRead", "status", "score", "startDate", "finishDate", "private")})
    STATE["sent"].append([r["trackerId"], r["remoteId"], r["lastChapterRead"]])


def tracker_answer(q, v):
    """Suwayomi's trackers, with made-up ones; None for any other question."""
    s = STATE
    down = lambda tid: tid in s["trackers_down"]
    if "trackers{nodes{" in q:
        return {"trackers": {"nodes": s["trackers"]}}, None
    if "trackRecords{nodes{" in q and "manga(id:" in q:
        return {"manga": {"trackRecords": {"nodes": [record_obj(r) for r in s["tracks"].values() if r["mangaId"] == v["id"]]}}}, None
    if "isRead:{equalTo:true}" in q and "mangaId:{equalTo:$m}" in q:
        return {"chapters": {"nodes": [{"chapterNumber": c["chapterNumber"]} for c in chapters_of(v["m"]) if c["isRead"]]}}, None
    if "loginTrackerOAuth(" in q:
        tracker = tracker_of(v["t"])
        if not tracker or "access_token=good" not in v["u"]:
            return None, "cannot find token"
        tracker.update(isLoggedIn=True, isTokenExpired=False)
        return {"loginTrackerOAuth": {"isLoggedIn": True}}, None
    if "loginTrackerCredentials(" in q:
        tracker = tracker_of(v["t"])
        if not tracker or (v["n"], v["p"]) != ("reader", "secret"):
            return None, "Login failed"
        tracker.update(isLoggedIn=True, isTokenExpired=False)
        return {"loginTrackerCredentials": {"isLoggedIn": True}}, None
    if "logoutTracker(" in q:
        tracker_of(v["t"]).update(isLoggedIn=False, isTokenExpired=False)
        return {"logoutTracker": {"isLoggedIn": False}}, None
    if "searchTracker(" in q:
        if down(v["t"]):
            return None, "timeout"
        plain = lambda text: "".join(ch for ch in text.lower() if ch.isalnum())
        wanted = plain(v["q"])
        found = [m for m in s["mangas"].values() if wanted and (wanted in plain(m["title"]) or plain(m["title"]) in wanted)][:3]
        results = []
        for m in found:
            # A novel of the same name comes first, so the best match is not simply the first.
            for rid in (v["t"] * 1000 + 4000 + m["id"], v["t"] * 1000 + m["id"]):
                remote = remote_of(v["t"], rid)
                results.append({"remoteId": str(rid), "title": remote["title"], "totalChapters": remote["total"],
                                "trackingUrl": f"https://{tracker_of(v['t'])['name'].lower()}.example/manga/{rid}",
                                "summary": f"The story of {m['title']}.", "publishingStatus": "Publishing",
                                "publishingType": "Novel" if "(Novel)" in remote["title"] else "Manga", "startDate": "2019-04-01"})
        return {"searchTracker": {"trackSearches": results}}, None
    if "bindTrack(" in q and "unbindTrack(" not in q:
        if down(v["t"]):
            return None, "timeout"
        rid = str(v["r"])
        rec_id = max(s["tracks"], default=0) + 1
        r = {"id": rec_id, "mangaId": v["m"], "trackerId": v["t"], "remoteId": rid}
        take_remote(r)
        r["private"] = bool(v.get("p"))
        last = last_read_here(v["m"])
        if r["status"] == 5:
            r["status"] = 1
        if last > r["lastChapterRead"]:
            r["lastChapterRead"] = last
        send_remote(r)
        s["tracks"][rec_id] = r
        return {"bindTrack": {"trackRecord": {"id": rec_id}}}, None
    if "bindTrackRecord(" in q:
        old = s["tracks"][v["r"]]
        rec_id = max(s["tracks"]) + 1
        s["tracks"][rec_id] = dict(old, id=rec_id, mangaId=v["m"])
        return {"bindTrackRecord": {"trackRecord": {"id": rec_id}}}, None
    if "unbindTrack(" in q:
        r = s["tracks"].pop(v["r"])
        if v.get("d") and tracker_of(r["trackerId"])["supportsTrackDeletion"]:
            s["remote"].pop(f"{r['trackerId']}:{r['remoteId']}", None)
        return {"unbindTrack": {"trackRecord": None}}, None
    if "updateTrack(" in q:
        i = v["i"]
        r = s["tracks"][i["recordId"]]
        if down(r["trackerId"]):
            return None, "timeout"
        for key, field in (("status", "status"), ("lastChapterRead", "lastChapterRead"), ("scoreString", "score"),
                           ("startDate", "startDate"), ("finishDate", "finishDate"), ("private", "private")):
            if key in i:
                r[field] = i[key]
        send_remote(r)
        return {"updateTrack": {"trackRecord": {"id": r["id"]}}}, None
    if "fetchTrack(" in q:
        r = s["tracks"][v["r"]]
        if down(r["trackerId"]):
            return None, "timeout"
        take_remote(r)
        return {"fetchTrack": {"trackRecord": {"id": r["id"]}}}, None
    if "trackProgress(" in q:
        # As Suwayomi: nothing when the last read chapter is what the link has; the tracker read
        # first; only ever forward; a failing tracker leaves the link as it was.
        last = last_read_here(v["m"])
        for r in [r for r in s["tracks"].values() if r["mangaId"] == v["m"]]:
            tracker = tracker_of(r["trackerId"])
            if last <= 0 or last == r["lastChapterRead"] or not tracker["isLoggedIn"] or tracker["isTokenExpired"] or down(r["trackerId"]):
                continue
            take_remote(r)
            if last > r["lastChapterRead"]:
                r["lastChapterRead"] = last
                send_remote(r)
        return {"trackProgress": {"trackRecords": [record_obj(r) for r in s["tracks"].values() if r["mangaId"] == v["m"]]}}, None
    return None


STATE = build()
LOCK = threading.RLock()
# Source lists being answered right now, and the most at once since the last reset.
BUSY = {"now": 0, "most": 0}
BUSY_LOCK = threading.Lock()


# ---------------------------------------------------------------- pictures
def png(width, height, color, stripe, border=0):
    """A plain picture with a band every 600 px, so scrolling can be seen, and an empty white
    border of that many pixels."""
    def rows():
        dark = bytes(max(0, c - 40) for c in color)
        white = b"\xff\xff\xff"
        side = white * border
        inner = width - 2 * border
        plain, band = b"\x00" + side + bytes(color) * inner + side, b"\x00" + side + dark * inner + side
        empty = b"\x00" + white * width
        return b"".join(empty if y < border or y >= height - border else band if (y // 60) % 10 == stripe else plain for y in range(height))
    return encode(width, height, rows())


def panels(width, height, color, turn):
    """A made-up comic page: three tiers of panels with white gutters, running off the edges like
    a printed page, so nothing counts as an empty border. `turn` mirrors the split tiers."""
    light, white, gutter = bytes(min(255, c + 45) for c in color), b"\xff\xff\xff", 14
    plain = bytes(color)
    def tier(split, light_first):
        left, right = (light, plain) if light_first else (plain, light)
        at = int(width * (1 - split if turn else split))
        return b"\x00" + left * at + white * gutter + right * (width - at - gutter)
    lines = [b"\x00" + plain * width, b"\x00" + white * width, tier(0.58, True), tier(0.36, False)]
    ends = [int(height * 0.3), int(height * 0.64)]
    def line(y):
        if any(end <= y < end + gutter for end in ends):
            return lines[1]
        return lines[0] if y < ends[0] else lines[2] if y < ends[1] else lines[3]
    return encode(width, height, b"".join(line(y) for y in range(height)))


def encode(width, height, raw):
    body = zlib.compress(raw, 6)
    chunk = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + chunk(b"IDAT", body) + chunk(b"IEND", b"")


PICTURES = {}
HOOKS = []  # what webhooks sent to /__hook/...
PUSHES = []  # what was pushed to /push/<device>, as a browser's push service gets it
# A stand-in for the Telegram API at /telegram/bot<token>/<method>. Tokens: 123:good, 123:hooked
# (has a webhook), 123:busy (another program reads it), 123:blocked (messages are refused).
TELEGRAM = {"updates": [], "sent": [], "next": 1, "blocked": False}
BOT_TOKENS = ("123:good", "123:hooked", "123:busy", "123:blocked")
# A stand-in for AniList at /anilist: the title of LONG_STRIP has one clear match, that of MIXED
# three loose ones, "Correct Name" one, anything else none. GET /__anilist lists the searches,
# and in "info" the titles whose names and details were asked for.
ANILIST = {"searches": [], "info": [], "down": False}
# A stand-in for MangaUpdates at /mangaupdates: the title of LONG_STRIP has one clear match (and
# a novel of the same name, never offered), that of MIXED three loose ones, "Correct Name" one,
# anything else none. GET /__mangaupdates lists the searches and the series fetched.
MANGAUPDATES = {"searches": [], "fetched": [], "down": False}
# Stand-ins for Komga at /komga (API key "komga-key") and Kavita at /kavita (API key "kavita-key"):
# GET /__others lists the scans asked for; POST /__others {"down": true} makes both fail.
# Komga and Kavita: scans asked for, chapters marked read there (by Suwayomi's chapter id), the
# files they know of as of their last scan (None until the first look), and whether a scan
# leaves those files as they were ("frozen") or the servers do not answer ("down").
OTHERS = {"scans": [], "read": [], "files": None, "frozen": False, "down": False}
KAVITA_CHAPTER = 500000  # Kavita's chapter ids differ from Suwayomi's
KOMGA_LIBRARIES = [{"id": "0A1", "name": "Manga", "root": "/data/mangas"}, {"id": "0B2", "name": "Comics", "root": "/data/comics"}]
KAVITA_LIBRARIES = [{"id": 1, "name": "Manga"}, {"id": 2, "name": "Books"}]


def mangaupdates_search(name):
    MANGAUPDATES["searches"].append(name)
    titles = {m["id"]: m["title"] for m in STATE["mangas"].values()}
    def hit(sid, title, kind="Manga", year="2015", matched=None):
        return {"record": {"series_id": sid, "title": title, "year": year, "type": kind, "url": f"https://www.mangaupdates.com/series/{sid}"}, "hit_title": matched or title}
    if name == titles[LONG_STRIP]:
        found = [hit(7000, name, "Novel"), hit(7001, name), hit(7002, name + " Side Stories", year="2017")]
    elif name == titles[MIXED]:
        found = [hit(7101, name + " Side Story"), hit(7102, "The " + name, "Manhwa", matched="Its English Name"), hit(7103, "Another Story")]
    elif name == "Correct Name":
        found = [hit(7200, "Correct Name")]
    else:
        found = []
    return {"total_hits": len(found), "page": 1, "per_page": 12, "results": found}


def mangaupdates_series(sid, part):
    """A series, or its groups and releases. 7001 is ahead of the source (8 against its 3)."""
    MANGAUPDATES["fetched"].append(sid)
    latest = {7001: 8, 7102: 90, 7002: 3}.get(sid)
    if part == "groups":
        return {"group_list": [
            {"group_id": 1, "name": f"Harbor Scans {sid}", "url": f"https://www.mangaupdates.com/group/{sid}1", "active": False},
            {"group_id": 2, "name": "Lantern Team", "url": "https://elsewhere.example/lantern", "active": True}],
            "release_list": [{"id": 1, "title": "x", "volume": None, "chapter": str(latest or 1), "groups": [{"name": "Lantern Team"}], "release_date": "2026-12-01"}]}
    return {"series_id": sid, "title": f"Series {sid}", "url": f"https://www.mangaupdates.com/series/{sid}/series", "latest_chapter": latest,
            "completed": sid == 7002, "year": "2015", "type": "Manga"}


def anilist_info(mid):
    """Names, details and related titles of an AniList title, as its Media query answers them.
    5001 and 5002 are the matches of LONG_STRIP, 5102 one of MIXED (also called like title 10, by
    the same author), 5300 is called like a title only in the first source; others are plain."""
    titles = {m["id"]: m["title"] for m in STATE["mangas"].values()}
    base = titles[LONG_STRIP]
    def node(nid, romaji, year, kind="MANGA", english=None):
        return {"id": nid, "type": kind, "title": {"romaji": romaji, "english": english, "native": None}, "synonyms": [], "startDate": {"year": year}, "format": "MANGA", "chapters": None}
    plain = {"romaji": f"Plain Title {mid}", "english": None, "native": None, "synonyms": [], "story": [], "art": [], "related": [], "similar": [],
             "description": f"Made up for testing ({mid}).", "tags": [], "status": "RELEASING", "country": "JP"}
    known = {
        5001: {"english": "Lighthouse Bread", "romaji": base, "native": "灯台のパン屋", "synonyms": ["Bakery at the Cape"],
               "story": ["Mira Okada"], "art": ["Mira Okada"], "status": "FINISHED",
               "description": "A baker keeps the lighthouse lit.<br><br>~!The baker was a ghost all along.!~ Made up for testing &amp; more (5001).",
               "tags": [("Seaside", 90, False), ("Ghost reveal", 85, True)],
               "related": [("SEQUEL", node(5002, base + " Side Stories", 2017)), ("ADAPTATION", node(9001, base + " The Animation", 2019, "ANIME"))],
               "similar": [node(5003, titles[7], 2012)]},
        5002: {"english": "Lighthouse Bread: Side Stories", "romaji": base + " Side Stories", "story": ["Mira Okada"], "art": ["Rin Sato"],
               "related": [("PARENT", node(5001, base, 2015, english="Lighthouse Bread"))]},
        5102: {"english": "Its English Name", "romaji": "The " + titles[MIXED], "synonyms": [titles[10]], "story": ["Ana Sousa"], "country": "KR"},
        5300: {"english": "Winter River Returns", "romaji": "Fish and Chips Deluxe"},
    }
    m = plain | known.get(mid, {})
    return {"data": {"Media": {
        "id": mid, "siteUrl": f"https://anilist.co/manga/{mid}", "title": {"romaji": m["romaji"], "english": m["english"], "native": m["native"]},
        "synonyms": m["synonyms"], "description": m["description"], "genres": ["Drama"],
        "tags": [{"name": n, "rank": r, "isMediaSpoiler": spoiler, "isGeneralSpoiler": False} for n, r, spoiler in m["tags"]],
        "startDate": {"year": 2015}, "status": m["status"], "format": "MANGA", "countryOfOrigin": m["country"],
        "staff": {"edges": [{"role": "Story", "node": {"name": {"full": n}}} for n in m["story"]] + [{"role": "Art", "node": {"name": {"full": n}}} for n in m["art"]]},
        "relations": {"edges": [{"relationType": kind, "node": n} for kind, n in m["related"]]},
        "recommendations": {"nodes": [{"rating": 4, "mediaRecommendation": n} for n in m["similar"]]}}}}


def anilist(query, variables):
    def media(mid, romaji, english=None):
        return {"id": mid, "title": {"romaji": romaji, "english": english, "native": None}, "synonyms": [], "startDate": {"year": 2015}, "format": "MANGA", "chapters": 40}
    if "media(search" in query:
        name = variables.get("s", "")
        ANILIST["searches"].append(name)
        titles = {m["id"]: m["title"] for m in STATE["mangas"].values()}
        if name == titles[LONG_STRIP]:
            found = [media(5001, name), media(5002, name + " Side Stories")]
        elif name == titles[MIXED]:
            found = [media(5101, name + " Side Story"), media(5102, "The " + name, "Its English Name"), media(5103, "Another Story")]
        elif name == "Correct Name":
            found = [media(5200, "Correct Name")]
        else:
            found = []
        return {"data": {"Page": {"media": found}}}
    if "relations" in query:
        ANILIST["info"].append(variables["id"])
        return anilist_info(variables["id"])
    if "Media(id" in query:
        mid = variables["id"]
        return {"data": {
            "Media": {"id": mid, "siteUrl": f"https://anilist.co/manga/{mid}", "averageScore": 88, "popularity": 1234, "reviews": {"nodes": [
                {"summary": f"A review of {mid} & more <b>", "score": 90, "rating": 10, "ratingAmount": 12, "siteUrl": f"https://anilist.co/review/{mid}1", "user": {"name": "reader1"}},
                {"summary": "Too slow for me", "score": 40, "rating": 2, "ratingAmount": 9, "siteUrl": f"https://anilist.co/review/{mid}2", "user": {"name": "reader2"}}]}},
            "Page": {"threads": [
                {"title": f"Chapter 40 Discussion ({mid})", "replyCount": 7, "siteUrl": f"https://anilist.co/forum/thread/{mid}1", "repliedAt": int(time.time()) - 2 * DAY, "createdAt": 1},
                {"title": "Where to start?", "replyCount": 1, "siteUrl": f"https://anilist.co/forum/thread/{mid}2", "repliedAt": None, "createdAt": int(time.time())}]}}}
    return {"errors": [{"message": "Unknown query"}]}


def telegram(token, method, body):
    """Status and answer of the Telegram API."""
    if token not in BOT_TOKENS:
        return 401, {"ok": False, "error_code": 401, "description": "Unauthorized"}
    if method == "getMe":
        return 200, {"ok": True, "result": {"id": 1, "is_bot": True, "first_name": "Test", "username": "mangarove_test_bot"}}
    if method == "getWebhookInfo":
        return 200, {"ok": True, "result": {"url": "https://elsewhere.example/hook" if token == "123:hooked" else ""}}
    if method == "getUpdates":
        if token == "123:busy":
            return 409, {"ok": False, "error_code": 409, "description": "Conflict: terminated by other getUpdates request"}
        return 200, {"ok": True, "result": [u for u in TELEGRAM["updates"] if u["update_id"] >= body.get("offset", 0)]}
    if method == "sendMessage":
        if token == "123:blocked" or TELEGRAM["blocked"]:
            return 403, {"ok": False, "error_code": 403, "description": "Forbidden: bot was blocked by the user"}
        TELEGRAM["sent"].append({"token": token, "chat_id": str(body.get("chat_id")), "text": body.get("text", "")})
        return 200, {"ok": True, "result": {"message_id": len(TELEGRAM["sent"])}}
    return 404, {"ok": False, "error_code": 404, "description": "Not Found"}


def picture(key, width, height, color, stripe=0, border=0):
    if key not in PICTURES:
        PICTURES[key] = png(width, height, color, stripe, border)
    return PICTURES[key]


def color_of(n):
    rng = random.Random(n)
    return (rng.randint(60, 200), rng.randint(60, 200), rng.randint(60, 200))


# ---------------------------------------------------------------- objects
def source_of(manga):
    s = next(s for s in SOURCES if s["id"] == manga["sourceId"])
    s = next((x for x in STATE["sources"] if x["id"] == s["id"]), s)
    return {"id": s["id"], "displayName": s["displayName"], "name": s["name"], "extension": {"pkgName": s["pkg"]}}


def source_obj(x):
    return {k: x[k] for k in ("id", "displayName", "lang", "supportsLatest", "meta", "isConfigurable")} | {"extension": {"pkgName": x["pkg"], "contentWarning": next((o[3] for o in OFFERED if o[0] == x["pkg"]), "SAFE")}}


def aliased(preference):
    """The current value under the name the query gives it for this kind (see src/suwayomi/extensions.rs)."""
    name = {"SwitchPreference": "on", "CheckBoxPreference": "on", "MultiSelectListPreference": "chosen"}.get(preference["__typename"], "value")
    return {name: preference.get("currentValue"), name + "Default": preference.get("default")}


def all_extensions():
    """Installed and offered, with the 1500 more of the fault many_extensions."""
    extensions = [dict(e, isInstalled=e.get("isInstalled", True)) for e in STATE["extensions"]]
    if STATE["faults"].get("many_extensions"):
        langs = ["en", "es", "fr", "de", "ja", "ko", "it", "pt"]
        extensions += [offered_extension(f"org.example.many{n:04d}", f"Example Source {n:04d}", langs[n % len(langs)], "SAFE") for n in range(1500)]
    return extensions


def chapter_obj(c):
    return {k: v for k, v in c.items() if k != "pages"} | {"pageCount": c["pages"], "manga": manga_brief(STATE["mangas"][c["mangaId"]])}


def manga_brief(m):
    return {"id": m["id"], "title": m["title"], "inLibraryAt": m["inLibraryAt"]}


def chapters_of(mid):
    return sorted((c for c in STATE["chapters"].values() if c["mangaId"] == mid and not c.get("gone")), key=lambda c: c["sourceOrder"])


def manga_obj(m, with_chapters):
    fresh = m["id"] in STATE["faults"].get("fresh", [])
    own = [] if fresh else chapters_of(m["id"])
    read = [c for c in own if c["lastReadAt"] != "0"]
    last = max(read, key=lambda c: int(c["lastReadAt"]), default=None)
    out = {k: v for k, v in m.items() if k not in ("categories", "sourceId")}
    out |= {
        "thumbnailUrl": f"/api/v1/manga/{m['id']}/thumbnail", "source": source_of(m),
        "categories": {"nodes": [{"id": i} for i in m["categories"]]},
        "unreadCount": sum(not c["isRead"] for c in own), "downloadCount": sum(c["isDownloaded"] for c in own),
        "lastReadChapter": {"lastReadAt": last["lastReadAt"], "chapterNumber": last["chapterNumber"]} if last else None,
    }
    if fresh:
        out["initialized"] = False
    if with_chapters:
        out["chapters"] = {"nodes": [{k: v for k, v in c.items() if k != "pages"} | {"pageCount": c["pages"]} for c in own]}
    return out


def category_obj(c):
    return {"id": c["id"], "name": c["name"], "order": c["order"], "meta": c["meta"], "default": c["id"] == 0,
            "includeInUpdate": c["includeInUpdate"], "includeInDownload": c["includeInDownload"]}


def filters():
    leaf = lambda name: {"__typename": "TriStateFilter", "name": name, "state": "IGNORE"}
    # After the fault "new_filters", as after an update of the source: Status is gone, a genre came first.
    changed = STATE["faults"].get("new_filters")
    return [
        {"__typename": "HeaderFilter", "name": "Filters are ignored with a text search"},
        *([] if changed else [{"__typename": "SelectFilter", "name": "Status", "values": ["Any", "Ongoing", "Completed"], "index": 0}]),
        {"__typename": "SortFilter", "name": "Sort", "values": ["Popular", "Latest", "A-Z"], "sort": {"index": 0, "ascending": False}},
        {"__typename": "CheckBoxFilter", "name": "Only completed", "on": False},
        {"__typename": "GroupFilter", "name": "Genres", "filters": [leaf(g) for g in (["Zombies"] if changed else []) + GENRES]},
    ]


# ---------------------------------------------------------------- GraphQL
def page_of(items, variables):
    offset, first = variables.get("o", 0), variables.get("n", len(items))
    return items[offset:offset + first]


def answer(query, v):
    """Returns (data, error). Only what Mangarove asks for; the shapes follow Suwayomi."""
    s, faults = STATE, STATE["faults"]
    q = query
    is_change = q.lstrip().startswith("mutation")
    if is_change:
        name = re.search(r"\{\s*(\w+)", q[q.index("{"):]).group(1)
        s["log"].append({"at": time.time(), "name": name, "variables": v})
        if faults.get("slow_writes") and name in ("updateChapter", "updateChapters"):
            time.sleep(faults["slow_writes"])

    tracked = tracker_answer(q, v)
    if tracked:
        return tracked

    # ---- upkeep: backups, caches, versions
    if "createBackup" in q:
        flags = {k: v.get(short) for k, short in (("includeManga", "m"), ("includeCategories", "c"), ("includeChapters", "ch"),
                 ("includeTracking", "t"), ("includeHistory", "h"), ("includeClientData", "cd"), ("includeServerSettings", "s"))}
        name = f"suwayomi_{time.strftime('%Y-%m-%d_%H-%M')}.tachibk"
        content = {"mock_backup": 1, "flags": flags, "titles": sum(m["inLibrary"] for m in s["mangas"].values()) if flags["includeManga"] else 0,
                   "sources": [{"id": x["id"], "name": x["name"]} for x in SOURCES] + [{"id": "9999", "name": "Old Source"}],
                   "trackers": ["AniList"] if flags["includeTracking"] else []}
        s["backups"][name] = gzip.compress(json.dumps(content).encode())
        return {"createBackup": {"url": f"/api/graphql/files/backup/{name}"}}, None
    if "validateBackup" in q or "restoreBackup" in q:
        content, error = read_backup(v.get("b"))
        if error:
            where = "validateBackup" if "validateBackup" in q else "restoreBackup"
            return None, f"Exception while fetching data (/{where}) : {error}\n\tat java.util.zip.Inflater"
        if "validateBackup" in q:
            installed = {x["id"] for x in SOURCES}
            return {"validateBackup": {"missingSources": [{"id": int(x["id"]), "name": x["name"]} for x in content["sources"] if x["id"] not in installed],
                                       "missingTrackers": [{"name": t} for t in content["trackers"]]}}, None
        rid = f"restore-{len(s['restores']) + 1}"
        s["restores"][rid] = {"at": time.time(), "total": max(1, content["titles"] // 10)}
        return {"restoreBackup": {"id": rid, "status": restore_status(rid)}}, None
    if "restoreStatus" in q:
        return {"restoreStatus": restore_status(v["id"])}, None
    if "clearCachedImages" in q:
        return {"clearCachedImages": {"cachedPages": True, "cachedThumbnails": True}}, None
    if "clearCookiesAndCache" in q:
        return {"clearCookiesAndCache": {"clientMutationId": None}}, None
    if "checkForServerUpdates" in q:
        return {"checkForServerUpdates": [{"channel": "Stable", "tag": "v2.1.1900", "url": "https://example.com/releases/v2.1.1900"},
                                          {"channel": "Preview", "tag": "v2.1.1950", "url": "https://example.com/releases/v2.1.1950"}]}, None
    if "fetchManga(" in q:
        if v["id"] in faults.get("fail_refresh", []):
            return None, f"HTTP error 503 while refreshing {v['id']}"
        if v["id"] in faults.get("new_covers", []):
            # As Suwayomi does when the source gives a new cover: the kept one is forgotten.
            s["covers"][v["id"]] = s["covers"].get(v["id"], 0) + 1
            faults["new_covers"].remove(v["id"])
        return {"fetchManga": {"manga": {"id": v["id"]}}}, None

    if "fetchChapterPages" in q:
        c = s["chapters"].get(v["id"])
        if c is None:
            return None, "Chapter not found"
        if c.get("gone"):
            return None, "Exception while fetching data (/fetchChapterPages) : Refresh the chapter list\n\tat kotlinx.Something"
        if str(c["id"]) in faults.get("fail_pages", {}):
            return None, faults["fail_pages"][str(c["id"])]
        m = s["mangas"][c["mangaId"]]
        return {"fetchChapterPages": {"pages": [f"/api/v1/manga/{m['id']}/chapter/{c['sourceOrder']}/page/{p}" for p in range(c["pages"])]}}, None
    if "mangas(condition:{inLibrary:true})" in q:
        if faults.get("empty_library"):
            return {"mangas": {"nodes": []}}, None
        return {"mangas": {"nodes": [manga_obj(m, False) for m in s["mangas"].values() if m["inLibrary"]]}}, None
    if re.search(r"\bmanga\(id:", q) and not is_change:
        m = s["mangas"].get(v["id"])
        return ({"manga": manga_obj(m, True)}, None) if m else (None, "Manga not found")
    if re.search(r"\bchapter\(id:", q):
        c = s["chapters"].get(v["id"])
        if c is None:
            return None, "The field at path '/chapter' was declared as a non null type, but the code involved in retrieving data has wrongly returned a null value."
        m = s["mangas"][c["mangaId"]]
        # Titles 1 and 2 have web pages per chapter; the others only that of the title.
        url = f"https://example.com/chapter/{c['id']}" if c["mangaId"] in (1, 2) else None
        return {"chapter": {"mangaId": c["mangaId"], "chapterNumber": c["chapterNumber"], "realUrl": url,
                            "manga": {"realUrl": m["realUrl"]}}}, None
    if "metas(filter:{key:{equalTo:$k}})" in q:
        value = s["global_meta"].get(v["k"])
        return {"metas": {"nodes": [] if value is None else [{"key": v["k"], "value": value}]}}, None
    if "setGlobalMeta" in q:
        s["global_meta"][v["k"]] = v["v"]
        return {"setGlobalMeta": {"meta": {"key": v["k"]}}}, None
    if "{sources{" in q:
        if faults.get("no_sources"):
            return {"sources": {"nodes": []}, "metas": {"nodes": []}}, None
        return {"sources": {"nodes": [source_obj(x) for x in s["sources"]]}, "metas": {"nodes": []}}, None
    if "source(id:" in q and "preferences" in q:
        x = next((x for x in s["sources"] if x["id"] == v["id"]), None)
        if x is None:
            return None, "Source not found"
        prefs = [{k: val for k, val in p.items() if k not in ("currentValue", "default")} | aliased(p) for p in x["preferences"]]
        return {"source": source_obj(x) | {"preferences": prefs}}, None
    if "updateSourcePreference" in q:
        i = v["i"]
        x = next(x for x in s["sources"] if x["id"] == i["source"])
        change = i["change"]
        pref = x["preferences"][change["position"]]
        field = {"SwitchPreference": "switchState", "CheckBoxPreference": "checkBoxState", "EditTextPreference": "editTextState",
                 "ListPreference": "listState", "MultiSelectListPreference": "multiSelectState"}[pref["__typename"]]
        if field not in change:
            return None, f"Expected {field} for the preference at {change['position']}"
        pref["currentValue"] = change[field]
        return {"updateSourcePreference": {"source": {"id": x["id"]}}}, None
    if "setSourceMeta" in q:
        meta = v["i"]["meta"]
        x = next(x for x in s["sources"] if x["id"] == meta["sourceId"])
        x["meta"] = [m for m in x["meta"] if m["key"] != meta["key"]] + [{"key": meta["key"], "value": meta["value"]}]
        return {"setSourceMeta": {"meta": {"key": meta["key"]}}}, None
    if "fetchSourceManga" in q:
        i = v["i"]
        if faults.get("endless") == i["source"]:
            first = 900000 + i["page"] * 20
            return {"fetchSourceManga": {"hasNextPage": True, "mangas": [{"id": first + k, "title": f"Endless {first + k}"} for k in range(20)]}}, None
        found = [m for m in s["mangas"].values() if m["sourceId"] == i["source"]]
        if i["type"] == "SEARCH" and i.get("query"):
            words = i["query"].lower().split()
            found = [m for m in found if any(w in m["title"].lower() for w in words)]
        if i["type"] == "LATEST":
            found = found[::-1]
        page = found[(i["page"] - 1) * 20: i["page"] * 20]
        return {"fetchSourceManga": {"hasNextPage": len(found) > i["page"] * 20, "mangas": [{"id": m["id"], "title": m["title"]} for m in page]}}, None
    if "source(id:" in q and "filters" in q:
        return {"source": {"filters": filters()}}, None
    if "source(id:" in q and "iconUrl" in q:
        pkg = next((x["pkg"] for x in s["sources"] if x["id"] == v["id"]), "unknown")
        return {"source": {"iconUrl": f"/api/v1/extension/icon/{pkg}.png"}}, None
    if "aboutServer" in q:
        return {"aboutServer": {"version": "v2.1.1867", "name": "Suwayomi-Server (stand-in)", "buildType": "Stable"}}, None
    if "categories(order" in q:
        return {"categories": {"nodes": [category_obj(c) for c in sorted(s["categories"], key=lambda c: c["order"])]}}, None
    if "lastUpdateTimestamp" in q:
        ch = s["check"]
        if faults.get("stuck_check"):
            m = s["mangas"][faults["stuck_check"]]
            source = next(x["displayName"] for x in SOURCES if x["id"] == m["sourceId"])
            running = {"status": "RUNNING", "manga": {"id": m["id"], "title": m["title"], "source": {"displayName": source}}}
            ch = dict(ch, running=True, total=10, finished=7, updates=[running])
        return {"lastUpdateTimestamp": {"timestamp": str(ch["last"] * 1000)},
                "libraryUpdateStatus": {"jobsInfo": {"isRunning": ch["running"], "totalJobs": ch["total"], "finishedJobs": ch["finished"]},
                                        "mangaUpdates": ch["updates"]}}, None
    if "{settings{" in q and not is_change:
        return {"settings": s["settings"]}, None
    if "downloadStatus{queue" in q and not is_change:
        queue = [{"progress": d["progress"], "state": d["state"], "tries": d.get("tries", 0), "position": i, "chapter": {"id": d["id"], "name": s["chapters"][d["id"]]["name"]},
                  "manga": manga_brief(s["mangas"][s["chapters"][d["id"]]["mangaId"]])} for i, d in enumerate(s["downloads"])]
        return {"downloadStatus": {"queue": queue, "state": s["downloader"]}}, None
    if "downloadStatus{state}" in q and not is_change:
        return {"downloadStatus": {"state": s["downloader"]}}, None
    if "extensions(condition:{pkgName" in q:
        found = [e for e in all_extensions() if e["pkgName"] == v["p"]]
        return {"extensions": {"nodes": [{"iconUrl": f"/api/v1/extension/icon/{e['pkgName']}.png"} for e in found]}}, None
    if "extensions(condition" in q:
        return {"extensions": {"nodes": [e for e in s["extensions"] if e.get("isInstalled", True)]}}, None
    if "{extensions{" in q and not is_change:
        return {"extensions": {"nodes": all_extensions()}}, None
    if "extensionStores{" in q and not is_change:
        return {"extensionStores": {"nodes": s["stores"]}}, None
    if "addExtensionStore" in q:
        address = v["i"]["indexUrl"]
        # As Suwayomi: it reads the repository first. Here only example.org answers, and not its missing.json.
        if not re.match(r"^https://example\.org/.+\.json$", address) or "missing" in address:
            return None, f"Failed to fetch extension store '{address}': HTTP error 404"
        store = {"name": "Example Repository" if address == REPO else "Second Repository", "indexUrl": address}
        s["stores"].append(store)
        if address != REPO:
            s["extensions"].append(offered_extension("org.example.second", "Second Shelf", "en", "SAFE", store=address))
        return {"addExtensionStore": {"extensionStore": store}}, None
    if "removeExtensionStore" in q:
        address = v["i"]["indexUrl"]
        gone = next((x for x in s["stores"] if x["indexUrl"] == address), None)
        s["stores"] = [x for x in s["stores"] if x["indexUrl"] != address]
        # What it offered goes with it; installed extensions stay.
        s["extensions"] = [e for e in s["extensions"] if e.get("isInstalled", True) or e.get("storeIndexUrl") != address]
        return {"removeExtensionStore": {"extensionStore": gone}}, None
    if "updateExtension(" in q:
        i = v["i"]
        e = next((e for e in s["extensions"] if e["pkgName"] == i["id"]), None)
        if e is None:
            return {"updateExtension": {"extension": None}}, None
        if i["patch"].get("install"):
            if i["id"] == "org.example.broken" or i["id"] in faults.get("install_fails", []):
                return None, "Failed to download the extension: HTTP error 404"
            e["isInstalled"] = True
            name, langs = next(((o[1], o[4]) for o in OFFERED if o[0] == i["id"]), (e["name"], [e.get("lang", "en")]))
            s["sources"] += [x for x in sources_of(i["id"], name, langs) if x["id"] not in {y["id"] for y in s["sources"]}]
        if i["patch"].get("uninstall"):
            e["isInstalled"] = False
            s["sources"] = [x for x in s["sources"] if x["pkg"] != i["id"]]
        return {"updateExtension": {"extension": {"pkgName": e["pkgName"], "isInstalled": e["isInstalled"]}}}, None
    if "mangaId:{in:" in q:
        wanted = set(v["ids"])
        return {"chapters": {"nodes": [{k: c[k] for k in ("id", "mangaId", "sourceOrder", "isRead", "isDownloaded", "chapterNumber")} for c in s["chapters"].values() if c["mangaId"] in wanted]}}, None
    if "id:{in:" in q and "chapters(" in q and "scanlator" in q:
        return {"chapters": {"nodes": [{k: s["chapters"][i][k] for k in ("id", "name", "scanlator", "isRead", "isDownloaded")}
                                       | {"manga": {"title": s["mangas"][s["chapters"][i]["mangaId"]]["title"]}} for i in v["ids"] if i in s["chapters"]]}}, None
    if "id:{in:" in q and "chapters(" in q:
        return {"chapters": {"nodes": [{"mangaId": s["chapters"][i]["mangaId"]} for i in v["ids"] if i in s["chapters"]]}}, None
    if "isRead:{equalTo:false}" in q and "inLibrary:{equalTo:true}" in q:
        return {"chapters": {"nodes": [{k: c[k] for k in ("mangaId", "chapterNumber", "sourceOrder", "scanlator", "name")} | {"pageCount": c["pages"]} for c in s["chapters"].values()
                                       if not c["isRead"] and not c.get("gone") and s["mangas"][c["mangaId"]]["inLibrary"]]}}, None
    if "chapters(" in q and not is_change:
        everything = list(s["chapters"].values())
        if "isDownloaded:true" in q:
            stored = [c for c in everything if c["isDownloaded"]]
            return {"chapters": {"nodes": [chapter_obj(c) for c in stored], "totalCount": len(stored)}}, None
        if "isBookmarked:true" in q or "lastReadAt:{greaterThan" in q:
            chosen = [c for c in everything if (c["isBookmarked"] if "isBookmarked:true" in q else c["lastReadAt"] != "0")]
            chosen.sort(key=lambda c: -int(c["lastReadAt"]))
            nodes = [chapter_obj(c) | {"fetchedAt": c["lastReadAt"]} for c in page_of(chosen, v)]  # the query asks fetchedAt:lastReadAt
            return {"chapters": {"nodes": nodes}}, None
        chosen = [c for c in everything if s["mangas"][c["mangaId"]]["inLibrary"]]
        chosen.sort(key=lambda c: (-int(c["fetchedAt"]), -c["sourceOrder"]))
        return {"chapters": {"nodes": [chapter_obj(c) for c in page_of(chosen, v)]}}, None

    # ---- changes
    if "updateChapter(" in q:
        apply_chapter([v["id"]], v["p"])
        return {"updateChapter": {"chapter": {"id": v["id"]}}}, None
    if "updateChapters(" in q:
        patch = v.get("p") or {"isBookmarked": v.get("on")}
        apply_chapter(v["ids"], patch)
        return {"updateChapters": {"chapters": [{"id": i} for i in v["ids"]]}}, None
    if "updateManga(" in q:
        s["mangas"][v["id"]]["inLibrary"] = v["in"]
        s["mangas"][v["id"]]["inLibraryAt"] = str(int(time.time()) if v["in"] else 0)
        return {"updateManga": {"manga": {"id": v["id"]}}}, None
    if "updateMangaCategories" in q:
        own = s["mangas"][v["id"]]["categories"]
        for cid in v["p"].get("addToCategories", []):
            if cid not in own:
                own.append(cid)
        for cid in v["p"].get("removeFromCategories", []):
            if cid in own:
                own.remove(cid)
        return {"updateMangaCategories": {"manga": {"id": v["id"]}}}, None
    if "createCategory" in q:
        new = {"id": max(c["id"] for c in s["categories"]) + 1, "name": v["n"], "order": len(s["categories"]), "meta": []}
        s["categories"].append(new)
        return {"createCategory": {"category": {"id": new["id"]}}}, None
    if "updateCategoryOrder" in q:
        own = sorted((c for c in s["categories"] if c["id"] != 0), key=lambda c: c["order"])
        moving = next(c for c in own if c["id"] == v["id"])
        own.remove(moving)
        own.insert(v["p"] - 1, moving)
        for i, c in enumerate(own, 1):
            c["order"] = i
        return {"updateCategoryOrder": {"categories": [{"id": c["id"]} for c in own]}}, None
    if "updateCategory(" in q:
        category = next(c for c in s["categories"] if c["id"] == v["id"])
        if "p" in v:
            category.update({k: v["p"][k] for k in ("includeInUpdate", "includeInDownload", "name") if k in v["p"]})
        else:
            category["name"] = v["n"]
        return {"updateCategory": {"category": {"id": v["id"]}}}, None
    if "setSettings" in q:
        s["settings"].update({k: val for k, val in v["s"].items() if k in s["settings"]})
        return {"setSettings": {"settings": s["settings"]}}, None
    if "startDownloader" in q or "stopDownloader" in q:
        s["downloader"] = "STARTED" if "startDownloader" in q else "STOPPED"
        return {"ok": {"downloadStatus": {"state": s["downloader"]}}}, None
    if "clearDownloader" in q:
        s["downloads"] = []
        return {"clearDownloader": {"downloadStatus": {"state": s["downloader"]}}}, None
    if "reorderChapterDownload" in q:
        queue = s["downloads"]
        moving = next((d for d in queue if d["id"] == v["id"]), None)
        if moving:
            queue.remove(moving)
            queue.insert(min(v["to"], len(queue)), moving)
        return {"reorderChapterDownload": {"downloadStatus": {"state": s["downloader"]}}}, None
    if "deleteCategory(" in q:
        s["categories"] = [c for c in s["categories"] if c["id"] != v["id"]]
        for m in s["mangas"].values():
            m["categories"] = [i for i in m["categories"] if i != v["id"]]
        return {"deleteCategory": {"category": {"id": v["id"]}}}, None
    if "setCategoryMeta" in q or "deleteCategoryMeta" in q:
        c = next(c for c in s["categories"] if c["id"] == v["id"])
        c["meta"] = [m for m in c["meta"] if m["key"] != v["k"]] + ([{"key": v["k"], "value": v["v"]}] if "setCategoryMeta" in q else [])
        return {"ok": {}}, None
    if "setMangaMeta" in q:
        m = s["mangas"][v["id"]]
        m["meta"] = [x for x in m["meta"] if x["key"] != v["k"]] + [{"key": v["k"], "value": v["v"]}]
        return {"setMangaMeta": {"meta": {"key": v["k"]}}}, None
    if "deleteMangaMeta" in q:
        m = s["mangas"][v["id"]]
        m["meta"] = [x for x in m["meta"] if x["key"] != v["k"]]
        return {"deleteMangaMeta": {"manga": {"id": m["id"]}}}, None
    if "fetchMangaAndChapters" in q:
        if v["id"] in faults.get("fail_refresh", []):
            return None, f"HTTP error 503 while refreshing {v['id']}"
        if v["id"] in faults.get("fresh", []):
            faults["fresh"] = [i for i in faults["fresh"] if i != v["id"]]
        return {"fetchMangaAndChapters": {"manga": {"id": v["id"]}}}, None
    if "updateMangasCategories" in q:
        for mid in v["ids"]:
            own = s["mangas"][mid]["categories"]
            for cid in v["p"].get("addToCategories", []):
                if cid not in own:
                    own.append(cid)
            for cid in v["p"].get("removeFromCategories", []):
                if cid in own:
                    own.remove(cid)
        return {"updateMangasCategories": {"mangas": [{"id": i} for i in v["ids"]]}}, None
    if "updateMangas(" in q:
        for mid in v["ids"]:
            s["mangas"][mid]["inLibrary"] = v["in"]
        return {"updateMangas": {"mangas": [{"id": i} for i in v["ids"]]}}, None
    if "enqueueChapterDownloads" in q:
        for cid in v["ids"]:
            if not s["chapters"][cid]["isDownloaded"] and all(d["id"] != cid for d in s["downloads"]):
                s["downloads"].append({"id": cid, "progress": 0.0, "state": "QUEUED"})
        return {"enqueueChapterDownloads": {"downloadStatus": {"state": "STARTED"}}}, None
    if "dequeueChapterDownloads" in q:
        s["downloads"] = [d for d in s["downloads"] if d["id"] not in v["ids"]]
        return {"dequeueChapterDownloads": {"downloadStatus": {"state": "STARTED"}}}, None
    if "deleteDownloadedChapters" in q:
        for cid in v["ids"]:
            s["chapters"][cid]["isDownloaded"] = False
        return {"deleteDownloadedChapters": {"chapters": [{"id": i} for i in v["ids"]]}}, None
    if "updateLibrary" in q:
        start_check(v.get("c") or [])
        return {"updateLibrary": {"updateStatus": {"jobsInfo": {"isRunning": True}}}}, None
    if "updateStop" in q:
        s["check"]["running"] = False
        faults.pop("stuck_check", None)
        return {"updateStop": {"clientMutationId": None}}, None
    if "fetchExtensions" in q:
        return {"fetchExtensions": {"extensions": s["extensions"]}}, None
    if "updateExtensions" in q:
        failed = [i for i in v["ids"] if i in faults.get("update_fails", [])]
        if failed:
            return None, f"Could not update {failed[0]}"
        for e in s["extensions"]:
            if e["pkgName"] in v["ids"]:
                e["hasUpdate"] = False
        return {"updateExtensions": {"extensions": [{"pkgName": i} for i in v["ids"]]}}, None
    return None, f"The stand-in does not know this query: {q[:80]}"


def read_backup(upload):
    """The content of a backup sent as a file, or why it cannot be read."""
    if not isinstance(upload, dict) or upload.get("upload") not in STATE["files"]:
        return None, "Variable 'b' has an invalid value: not a file part of a multipart request"
    try:
        content = json.loads(gzip.decompress(STATE["files"][upload["upload"]]))
        assert content.get("mock_backup") == 1
        return content, None
    except Exception:
        return None, "java.io.EOFException: Unexpected end of ZLIB input stream"


def restore_status(rid):
    """A restore takes about two seconds: categories, then titles one by one, then done."""
    r = STATE["restores"].get(rid)
    if r is None:
        return None
    t = time.time() - r["at"]
    if t < 0.3:
        return {"state": "RESTORING_CATEGORIES", "totalManga": r["total"], "mangaProgress": 0}
    if t < 2:
        return {"state": "RESTORING_MANGA", "totalManga": r["total"], "mangaProgress": min(r["total"], int((t - 0.3) / 1.7 * r["total"]))}
    return {"state": "SUCCESS", "totalManga": r["total"], "mangaProgress": r["total"]}


def multipart(handler):
    """A GraphQL request with files, as the GraphQL multipart request spec has it: the query in
    "operations", which variable each file is in "map", then the files. Each file becomes
    {"upload": <key in STATE["files"]>, "name": ..., "size": ...} so the log can show it."""
    boundary = handler.headers.get("Content-Type", "").split("boundary=", 1)[1].strip('"').encode()
    raw = handler.rfile.read(int(handler.headers.get("Content-Length", 0)))
    parts = {}
    for chunk in raw.split(b"--" + boundary)[1:]:
        if chunk.startswith(b"--"):
            break
        head, _, body = chunk.lstrip(b"\r\n").partition(b"\r\n\r\n")
        name = re.search(rb'name="([^"]*)"', head).group(1).decode()
        filename = re.search(rb'filename="([^"]*)"', head)
        parts[name] = (body[:-2] if body.endswith(b"\r\n") else body, filename and filename.group(1).decode())
    request = json.loads(parts["operations"][0])
    for key, paths in json.loads(parts["map"][0]).items():
        body, filename = parts[key]
        with LOCK:
            fid = len(STATE["files"]) + 1
            STATE["files"][fid] = body
        for path in paths:
            where, variable = path.split(".")
            assert where == "variables" and request["variables"][variable] is None, path
            request["variables"][variable] = {"upload": fid, "name": filename, "size": len(body)}
    return request


def apply_chapter(ids, patch):
    for cid in ids:
        c = STATE["chapters"][cid]
        if "isRead" in patch:
            c["isRead"] = patch["isRead"]
            if patch["isRead"]:
                c["lastReadAt"] = str(int(time.time()))
        if "lastPageRead" in patch:
            c["lastPageRead"] = patch["lastPageRead"]
            c["lastReadAt"] = str(int(time.time()))
        if "isBookmarked" in patch:
            c["isBookmarked"] = patch["isBookmarked"]


def start_check(categories=()):
    """A check that takes two seconds and finds one new chapter. Titles the rules leave out are
    skipped, as Suwayomi does; with categories, only their titles are looked at."""
    check = STATE["check"]
    rules, s = STATE["settings"], STATE
    updates = []
    for m in s["mangas"].values():
        if not m["inLibrary"] or (categories and not any(c in m["categories"] for c in categories)):
            continue
        own = chapters_of(m["id"])
        excluded = any(c["includeInUpdate"] == "EXCLUDE" and c["id"] in m["categories"] for c in s["categories"])
        skip = excluded or (rules["excludeCompleted"] and m["status"] == "COMPLETED") \
            or (rules["excludeNotStarted"] and not any(c["lastReadAt"] != "0" for c in own)) \
            or (rules["excludeEntryWithUnreadChapters"] and any(not c["isRead"] for c in own))
        updates.append({"status": "SKIPPED" if skip else "COMPLETE", "manga": {"id": m["id"], "title": m["title"]}})
    check.update(running=True, finished=0, total=len(updates), updates=updates, categories=list(categories))

    def run():
        for i in range(4):
            time.sleep(0.5)
            with LOCK:
                if not check["running"]:
                    return
                check["finished"] = (i + 1) * IN_LIBRARY // 4
        with LOCK:
            mid = 9
            n = len(chapters_of(mid)) + 1
            STATE["chapters"][mid * 10000 + n] = {
                "id": mid * 10000 + n, "mangaId": mid, "name": f"Chapter {n}", "chapterNumber": float(n), "sourceOrder": n,
                "isRead": False, "isDownloaded": False, "isBookmarked": False, "lastPageRead": 0, "scanlator": None,
                "uploadDate": str(int(time.time()) * 1000), "fetchedAt": str(int(time.time())), "lastReadAt": "0", "pages": 5}
            check.update(running=False, last=int(time.time()))
    threading.Thread(target=run, daemon=True).start()


def downloader():
    """Works through the queue, half a chapter a second."""
    while True:
        time.sleep(0.5)
        with LOCK:
            queue = [d for d in STATE["downloads"] if d["state"] != "ERROR"]
            if queue and STATE["downloader"] == "STARTED":
                first = queue[0]
                if first["id"] in STATE["faults"].get("fail_downloads", []):
                    first.update(state="ERROR", tries=3, progress=0.0)
                    continue
                first["state"] = "DOWNLOADING"
                first["progress"] = round(first["progress"] + 0.25, 2)
                if first["progress"] >= 1:
                    STATE["chapters"][first["id"]]["isDownloaded"] = True
                    STATE["downloads"].remove(first)


def trackers_state():
    return {k: STATE[k] for k in ("trackers", "remote", "sent", "trackers_down")} | {"tracks": list(STATE["tracks"].values())}


def file_of(c):
    """Where Suwayomi keeps a chapter's CBZ, as Komga and Kavita see it: characters a file name
    cannot hold replaced, the group first when there is one."""
    safe = lambda name: re.sub(r'[\\/:*?"<>|]', "_", name)
    name = f"{c['scanlator']}_{c['name']}" if c.get("scanlator") else c["name"]
    return f"/data/mangas/Mock Source (EN)/{safe(STATE['mangas'][c['mangaId']]['title'])}/{safe(name)}.cbz"


def rescan():
    if not OTHERS["frozen"]:
        OTHERS["files"] = {c["id"]: file_of(c) for c in STATE["chapters"].values() if c["isDownloaded"]}


def known_files():
    if OTHERS["files"] is None:
        rescan()
    return OTHERS["files"] or {}


def series_named(search, files):
    """Series with files, by their folder's name, as a search finds them."""
    plain = lambda text: "".join(ch for ch in text.lower() if ch.isalnum())
    titles = {STATE["chapters"][cid]["mangaId"]: where.split("/")[-2] for cid, where in files.items()}
    return [(mid, name) for mid, name in sorted(titles.items()) if plain(search) and plain(search) in plain(name)]


# ---------------------------------------------------------------- HTTP
class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    # One packet per answer: headers and body written apart stall on delayed ACKs (40 ms each).
    wbufsize = 1 << 16
    disable_nagle_algorithm = True

    def log_message(self, *_):
        pass

    def send(self, status, body, kind="application/json"):
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def others(self, method):
        """Komga and Kavita: their libraries, scans, and books found by name and marked read,
        behind their API keys."""
        path, _, query = self.path.partition("?")
        args = {k: urllib.parse.unquote_plus(v) for k, v in (p.split("=", 1) for p in query.split("&") if "=" in p)}
        raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        if OTHERS["down"]:
            return self.send(503, {"error": "down"})
        files = known_files()
        if path.startswith("/komga/"):
            if self.headers.get("X-API-Key") != "komga-key":
                return self.send(401, {"error": "Unauthorized"})
            if method == "GET" and path == "/komga/api/v1/libraries":
                return self.send(200, KOMGA_LIBRARIES)
            found = re.fullmatch(r"/komga/api/v1/libraries/(\w+)/scan", path)
            if method == "POST" and found:
                OTHERS["scans"].append(["komga", found.group(1)])
                rescan()
                return self.send(202, b"")
            if method == "GET" and path == "/komga/api/v1/series":
                return self.send(200, {"content": [{"id": f"S{mid}", "name": name} for mid, name in series_named(args.get("search", ""), files)]})
            found = re.fullmatch(r"/komga/api/v1/series/S(\d+)/books", path)
            if method == "GET" and found:
                done = {cid for kind, cid in OTHERS["read"] if kind == "komga"}
                return self.send(200, {"content": [{"id": f"B{cid}", "url": where, "readProgress": {"completed": True} if cid in done else None}
                                                   for cid, where in files.items() if STATE["chapters"][cid]["mangaId"] == int(found.group(1))]})
            found = re.fullmatch(r"/komga/api/v1/books/B(\d+)/read-progress", path)
            if method == "PATCH" and found and int(found.group(1)) in files and json.loads(raw or b"{}").get("completed"):
                OTHERS["read"].append(["komga", int(found.group(1))])
                return self.send(204, b"")
            return self.send(404, {"error": "Not found"})
        if method == "POST" and path == "/kavita/api/Plugin/authenticate":
            if args.get("apiKey") != "kavita-key":
                return self.send(401, {"error": "Unauthorized"})
            return self.send(200, {"id": 1, "username": "reader", "token": "kavita-token", "apiKey": args["apiKey"]})
        if self.headers.get("Authorization") != "Bearer kavita-token":
            return self.send(401, {"error": "Unauthorized"})
        if method == "GET" and path == "/kavita/api/Library/libraries":
            return self.send(200, KAVITA_LIBRARIES)
        if method == "POST" and path == "/kavita/api/Library/scan":
            OTHERS["scans"].append(["kavita", args.get("libraryId")])
            rescan()
            return self.send(200, b"")
        if method == "POST" and path == "/kavita/api/Library/scan-all":
            OTHERS["scans"].append(["kavita", "all"])
            rescan()
            return self.send(200, b"")
        if method == "GET" and path == "/kavita/api/Search/search":
            return self.send(200, {"series": [{"seriesId": mid, "name": name, "libraryId": 1} for mid, name in series_named(args.get("queryString", ""), files)]})
        if method == "GET" and path == "/kavita/api/Series/volumes":
            mine = [(cid, where) for cid, where in files.items() if STATE["chapters"][cid]["mangaId"] == int(args.get("seriesId", 0))]
            return self.send(200, [{"id": 1, "chapters": [{"id": KAVITA_CHAPTER + cid, "files": [{"id": cid, "filePath": where}]} for cid, where in mine]}])
        if method == "POST" and path == "/kavita/api/Reader/mark-multiple-read":
            body = json.loads(raw or b"{}")
            for kid in body.get("chapterIds", []):
                if kid - KAVITA_CHAPTER in files and STATE["chapters"][kid - KAVITA_CHAPTER]["mangaId"] == body.get("seriesId"):
                    OTHERS["read"].append(["kavita", kid - KAVITA_CHAPTER])
            return self.send(200, b"")
        return self.send(404, {"error": "Not found"})

    def body(self):
        return json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")

    def do_POST(self):
        global STATE
        if mock_oidc.handle(self, "POST"):
            return
        if self.path == "/anilist":
            request = self.body()
            if ANILIST["down"]:
                return self.send(500, {"errors": [{"message": "Internal Server Error"}]})
            return self.send(200, anilist(request.get("query", ""), request.get("variables") or {}))
        if self.path == "/__anilist":
            ANILIST["down"] = bool(self.body().get("down"))
            return self.send(200, ANILIST)
        if self.path == "/__trackers":
            change = self.body()
            with LOCK:
                if "down" in change:
                    STATE["trackers_down"] = change["down"]
                if "expire" in change:
                    tracker_of(change["expire"]).update(isLoggedIn=True, isTokenExpired=True)
                if "login" in change:
                    tracker_of(change["login"]).update(isLoggedIn=True, isTokenExpired=False)
                for key, fields in change.get("remote", {}).items():
                    tid, rid = key.split(":")
                    remote_of(int(tid), rid).update(fields)
            return self.send(200, trackers_state())
        if self.path == "/__others":
            change = self.body()
            for key in ("down", "frozen"):
                if key in change:
                    OTHERS[key] = bool(change[key])
            return self.send(200, OTHERS)
        if self.path.startswith(("/komga/", "/kavita/")):
            return self.others("POST")
        if self.path == "/mangaupdates/series/search":
            request = self.body()
            if MANGAUPDATES["down"]:
                return self.send(503, {"status": "exception", "reason": "down"})
            return self.send(200, mangaupdates_search(request.get("search", "")))
        if self.path == "/__mangaupdates":
            MANGAUPDATES["down"] = bool(self.body().get("down"))
            return self.send(200, MANGAUPDATES)
        found = re.match(r"/telegram/bot([^/]+)/(\w+)", self.path)
        if found:
            code, reply = telegram(found.group(1), found.group(2), self.body())
            return self.send(code, reply)
        if self.path == "/__telegram":
            # What a person writes to the bot, or {"blocked": true}.
            body = self.body()
            if "blocked" in body:
                TELEGRAM["blocked"] = body["blocked"]
            else:
                TELEGRAM["updates"].append({"update_id": TELEGRAM["next"], "message": {"text": body["text"], "chat": body["chat"]}})
                TELEGRAM["next"] += 1
            return self.send(200, {"ok": True})
        if self.path.startswith("/push/"):
            # A browser's push service. Devices named gone... no longer exist there.
            raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            PUSHES.append({"path": self.path, "length": len(raw), "headers": {k.lower(): v for k, v in self.headers.items()}})
            return self.send(410 if self.path.startswith("/push/gone") else 201, b"")
        if self.path.startswith("/__hook/"):
            # A webhook receiver: keeps what arrives. /__hook/fail answers 500, /__hook/away
            # redirects to another host.
            raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            HOOKS.append({"path": self.path, "body": raw.decode(), "headers": {k.lower(): v for k, v in self.headers.items()}})
            if self.path == "/__hook/fail":
                return self.send(500, {"error": "no"})
            if self.path == "/__hook/away":
                self.send_response(302)
                self.send_header("Location", "http://other.invalid/__hook/ok")
                self.send_header("Content-Length", "0")
                self.end_headers()
                return
            return self.send(204, b"")
        if self.path == "/__reset":
            mock_oidc.reset()
            HOOKS.clear()
            PUSHES.clear()
            TELEGRAM.update({"updates": [], "sent": [], "blocked": False})
            ANILIST.update({"searches": [], "info": [], "down": False})
            MANGAUPDATES.update({"searches": [], "fetched": [], "down": False})
            OTHERS.update({"scans": [], "read": [], "files": None, "frozen": False, "down": False})
            self.body()
            with LOCK:
                STATE = build()
            with BUSY_LOCK:
                BUSY["most"] = 0
            return self.send(200, {"ok": True})
        if self.path == "/__control":
            faults = self.body()
            with LOCK:
                for old in faults.pop("replace", []):
                    # As a refreshed list does when the source changed the chapter: the old one is forgotten.
                    chapter = STATE["chapters"].pop(old)
                    STATE["chapters"][old + 5000] = dict(chapter, id=old + 5000)
                for n in range(faults.pop("many_titles", 0)):
                    # A big library: titles in it with one unread chapter each.
                    mid = 1000 + n
                    STATE["mangas"][mid] = dict(STATE["mangas"][IN_LIBRARY], id=mid, title=f"Extra title {n:04d}", meta=[], categories=[])
                    STATE["chapters"][mid * 10000 + 1] = dict(STATE["chapters"][IN_LIBRARY * 10000 + 1], id=mid * 10000 + 1, mangaId=mid, isRead=False, lastReadAt="0")
                for mid in faults.pop("new_chapters", []):
                    # A chapter that just came in for this title, as a check finds it.
                    n = len(chapters_of(mid)) + 1
                    at = int(time.time()) + 2
                    STATE["chapters"][mid * 10000 + n] = {
                        "id": mid * 10000 + n, "mangaId": mid, "name": f"Chapter {n}", "chapterNumber": float(n), "sourceOrder": n,
                        "isRead": False, "isDownloaded": False, "isBookmarked": False, "lastPageRead": 0, "scanlator": None,
                        "uploadDate": str(at * 1000), "fetchedAt": str(at), "lastReadAt": "0", "pages": 5}
                for mid in faults.pop("failed_check", []):
                    m = STATE["mangas"][mid]
                    STATE["check"]["updates"].append({"status": "FAILED", "manga": {"id": mid, "title": m["title"]}})
                for old in faults.pop("renumber", []):
                    chapter = STATE["chapters"][old]
                    chapter["gone"] = True
                    new = old + 5000  # the same number under a new id, as a refreshed list has it
                    STATE["chapters"][new] = dict(chapter, id=new, gone=False)
                STATE["faults"].update(faults)
            return self.send(200, STATE["faults"])
        if self.path == "/__extensions":
            installed = self.body()
            with LOCK:
                pkgs = {e["pkgName"] for e in installed}
                offered = [e for e in STATE["extensions"] if not e.get("isInstalled", True) and e["pkgName"] not in pkgs]
                STATE["extensions"] = [dict(e, isInstalled=True) for e in installed] + offered
            return self.send(200, {"ok": True})
        if STATE["faults"].get("down"):
            self.close_connection = True
            return
        if self.headers.get("Content-Type", "").startswith("multipart/form-data"):
            request = multipart(self)
        else:
            request = self.body()
        query, variables = request.get("query", ""), request.get("variables") or {}
        if "fetchSourceManga" in query:
            return self.source_list(query, variables)
        if "fetchMangaAndChapters" in query:  # a slow source, outside the lock as a slow site would be
            time.sleep(STATE["faults"].get("refresh_delay", 0))
        if "fetchChapterPages" in query:
            time.sleep(STATE["faults"].get("pages_delay", 0))
        if "filters{" in query:
            time.sleep(STATE["faults"].get("filters_delay", 0))
        with LOCK:
            data, error = answer(query, variables)
        self.send(200, {"data": data, "errors": [{"message": error}]} if error else {"data": data})

    def source_list(self, query, variables):
        """A source's list, with its fault; the wait happens outside the lock, as a slow site would."""
        with BUSY_LOCK:
            BUSY["now"] += 1
            BUSY["most"] = max(BUSY["most"], BUSY["now"])
        try:
            source = variables["i"]["source"]
            fault = STATE["faults"].get("source_faults", {}).get(source)
            with LOCK:
                STATE["log"].append({"at": time.time(), "name": "fetchSourceManga", "variables": variables})
            if fault == "slow":
                time.sleep(10.5)
            if fault == "code":
                return self.send(200, {"data": None, "errors": [{"message": "Exception while fetching data (/fetchSourceManga) : java.util.NoSuchElementException: ArrayDeque is empty.\n\tat a.b(c)"}]})
            if fault in ("fail", "fail_once"):
                if fault == "fail_once":
                    STATE["faults"]["source_faults"].pop(source)
                return self.send(200, {"data": None, "errors": [{"message": f"HTTP error 503 from source {source}"}]})
            with LOCK:
                data, error = answer(query, variables)
            self.send(200, {"data": data, "errors": [{"message": error}]} if error else {"data": data})
        finally:
            with BUSY_LOCK:
                BUSY["now"] -= 1

    def do_PATCH(self):
        if self.path.startswith(("/komga/", "/kavita/")):
            return self.others("PATCH")
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        return self.send(404, {"error": "Not found"})

    def do_GET(self):
        if mock_oidc.handle(self, "GET"):
            return
        if self.path == "/__hooks":
            return self.send(200, HOOKS)
        if self.path == "/__push":
            return self.send(200, PUSHES)
        if self.path == "/__telegram":
            return self.send(200, TELEGRAM)
        if self.path == "/__anilist":
            return self.send(200, ANILIST)
        if self.path == "/__trackers":
            return self.send(200, trackers_state())
        icon = re.fullmatch(r"/api/v1/track/(\d+)/thumbnail", self.path)
        if icon:
            return self.send(200, picture(("tracker", icon.group(1)), 64, 64, color_of(int(icon.group(1)) * 7)), "image/png")
        if self.path == "/__mangaupdates":
            return self.send(200, MANGAUPDATES)
        if self.path == "/__others":
            return self.send(200, OTHERS)
        if self.path.startswith(("/komga/", "/kavita/")):
            return self.others("GET")
        found = re.fullmatch(r"/mangaupdates/series/(\d+)(/groups)?", self.path)
        if found:
            if MANGAUPDATES["down"]:
                return self.send(503, {"status": "exception", "reason": "down"})
            return self.send(200, mangaupdates_series(int(found.group(1)), "groups" if found.group(2) else "series"))
        if self.path == "/__log":
            with LOCK:
                return self.send(200, STATE["log"])
        if self.path == "/__busy":
            return self.send(200, BUSY)
        if STATE["faults"].get("down"):
            self.close_connection = True
            return
        page = re.match(r"/api/v1/manga/(\d+)/chapter/(\d+)/page/(\d+)", self.path)
        if page:
            mid, order, number = map(int, page.groups())
            if mid == LONG_STRIP:  # long strip pages, 9000 to 15000 px tall
                height = 9000 + (order * 1237 + number * 2911) % 6000
                return self.send(200, picture(("tall", order, number), 720, height, color_of(order * 10 + number), number), "image/png")
            if mid == BORDERED:  # pages in a white frame, to cut off
                return self.send(200, picture(("framed", number), 720, 1100, color_of(number), 99, 80), "image/png")
            group = (mid % 6, number % 5)
            if ("page",) + group not in PICTURES:
                PICTURES[("page",) + group] = panels(720, 1100, color_of(group[0] * 10 + group[1]), number % 2)
            return self.send(200, PICTURES[("page",) + group], "image/png")
        cover = re.match(r"/api/v1/manga/(\d+)/thumbnail", self.path)
        if cover:
            mid = int(cover.group(1))
            changed = STATE["covers"].get(mid, 0)  # a new cover at the source has another colour
            return self.send(200, picture(("cover", mid, changed), 320, 480, color_of(mid + 1000 * changed), stripe=mid % 10), "image/png")
        backup = re.match(r"/api/graphql/files/backup/([\w.-]+)$", self.path)
        if backup and backup.group(1) in STATE["backups"]:
            return self.send(200, STATE["backups"][backup.group(1)], "application/octet-stream")
        if self.path.startswith("/api/v1/extension/icon/"):
            return self.send(200, picture(("icon", self.path), 64, 64, color_of(len(self.path))), "image/png")
        self.send(404, b"not found", "text/plain")


if __name__ == "__main__":
    threading.Thread(target=downloader, daemon=True).start()
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 4567
    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
