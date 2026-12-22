# Problems we found in upstream projects

Written 2026-10-21, updated 2026-12-19 (problems 13 to 19), 2026-12-20 and 2026-12-22 (problem 20). This file lists problems that we found in upstream projects while we worked on the CSS Loader fork and on the [steamui-watch](https://github.com/beallio/steamui-watch) mapping feeds:

- **CSS Loader** ([DeckThemes/SDH-CssLoader](https://github.com/DeckThemes/SDH-CssLoader)). We checked `main` at commit [`2951501`](https://github.com/DeckThemes/SDH-CssLoader/commit/295150180e278fac6c3f45e2295f1ff1f28f92f8). The latest upstream release is still v2.1.2 (7 July 2024). For the unreleased 2.2 mapping format, we checked the `dev` branch at commit [`4a10c2d`](https://github.com/DeckThemes/SDH-CssLoader/tree/4a10c2d79ae15d37b6849b1172cc1edcee4818ae).
- **CSS Loader mappings** ([DeckThemes/CSSLoader-Mappings](https://github.com/DeckThemes/CSSLoader-Mappings)), pipeline at commit `2db147c` (problem 20: [`4f3eb14`](https://github.com/DeckThemes/CSSLoader-Mappings/commit/4f3eb14002b70f727913132b1beab1de9bf06051)), and the feeds it publishes at `https://api.deckthemes.com/{stable,beta,mappings}.json`. We checked the live feeds on 2026-12-18 and 2026-12-19 (Steam Deck client 1797451042).
- **Decky Loader** ([SteamDeckHomebrew/decky-loader](https://github.com/SteamDeckHomebrew/decky-loader)), version 3.3.0.

Problems that come only from our Rust port are not in this list.

## Summary

| # | Project | Problem | How we know | Upstream report | Our fix |
|---|---|---|---|---|---|
| 1 | CSS Loader | Fixes on `main` are not released | Release list | [#129](https://github.com/DeckThemes/SDH-CssLoader/issues/129) (open, ours) | Our own releases |
| 2 | CSS Loader | After a restart, the first "turn theme off" does not remove its CSS | Source; test on VM | None | [`4210062`](https://github.com/beallio/SDH-CssLoader/commit/4210062) |
| 3 | CSS Loader | Installed Themes list in Settings is empty until you open Quick Access | Source; test on VM | None | [`92f45b3`](https://github.com/beallio/SDH-CssLoader/commit/92f45b3) |
| 4 | CSS Loader | A removed stylesheet is not put back if the marker element stays | Source only | None | [`845bc4c`](https://github.com/beallio/SDH-CssLoader/commit/845bc4c) |
| 5 | CSS Loader | Themes with the same priority can apply in a random order | Source only | None | [`bce7dd0`](https://github.com/beallio/SDH-CssLoader/commit/bce7dd0) |
| 6 | CSS Loader | A bad mapping download replaces the last good mapping file | Source only | None | [`2eb33d5`](https://github.com/beallio/SDH-CssLoader/commit/2eb33d5) |
| 7 | CSS Loader | Mapping updates stop after the first good download | Source only | None | [`2eb33d5`](https://github.com/beallio/SDH-CssLoader/commit/2eb33d5) |
| 8 | CSS Loader | Mapping downloads turn off TLS certificate checks | Source only | None | Rust client checks certificates |
| 9 | CSS Loader | Mapping downloads do not use ETags | Source; live HTTP test | [#131](https://github.com/DeckThemes/SDH-CssLoader/issues/131) (open, ours) | [`2bc9a0b`](https://github.com/beallio/SDH-CssLoader/commit/2bc9a0b) |
| 10 | Decky Loader | A local ZIP update stops halfway, with no error, when the file name is not the plugin name | Test on VM | [#993](https://github.com/SteamDeckHomebrew/decky-loader/issues/993) (open) | Shim runs a copy of the backend ([`2f18550`](https://github.com/beallio/SDH-CssLoader/commit/2f18550)) |
| 11 | Decky Loader | A reinstall removes the plugin from `pluginOrder` | Test on VM | [#679](https://github.com/SteamDeckHomebrew/decky-loader/issues/679) (open) | Fixed by hand on the VM only |
| 12 | Decky Loader | Plugin stops get SIGKILLed: the socket loop spins at end of file | Test on VM | [#975](https://github.com/SteamDeckHomebrew/decky-loader/issues/975) (open), PR [#972](https://github.com/SteamDeckHomebrew/decky-loader/pull/972) (open) | Shim patch ([`646d7fd`](https://github.com/beallio/SDH-CssLoader/commit/646d7fd)) |
| 13 | CSS Loader mappings | The feeds translate Steam's plain (literal) class names, so some theme rules stop matching or match the wrong elements | Live feeds; Steam code; test on VM | None | steamui-watch never translates a build's literal classes |
| 14 | CSS Loader mappings | Stable and beta feeds differ in 52 lists, although both branches run the same Steam build | Live feeds | None | steamui-watch builds both branches from the same data |
| 15 | CSS Loader mappings | Fewer theme class names reach a current Steam class | Live feeds; catalog scan | None | steamui-watch history repairs ([#62](https://github.com/beallio/steamui-watch/pull/62), [#63](https://github.com/beallio/steamui-watch/pull/63)) |
| 20 | CSS Loader mappings | Some names resolve to the class of a different property or module (twin swaps) | Pipeline output; Steam code | None | steamui-watch Vite matcher and reviewed pairs |
| 16 | CSS Loader (2.2, `dev`) | The 2.2 resolver can change a class that the current Steam build uses | Source; test with our file | None | Fork never translates current or literal classes |
| 17 | CSS Loader (2.2, `dev`) | Version lookup edge cases: an exact version wins on the wrong branch, and a missing match uses the last JSON value | Source only | None | Same lookup, plus the build's own literal list |
| 18 | CSS Loader (2.2, `dev`) | Mappings are not resolved again after a branch change or a Steam update while CSS Loader runs | Source only | None | Fork resolves again on each Steam reconnect and setting change |
| 19 | CSS Loader (2.2, `dev`) | Problems 6 to 8 are still in the 2.2 code, and a failed 2.2 load has no fallback | Source only | None | Fork validates first and falls back to the 2.1 lists |

"Source only" means that we read the upstream code but did not make the problem occur on a device.

Upstream source links for problems 1 to 9 use this base: `https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/`. Links for problems 16 to 19 use the `dev` commit: `https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/`.

---

## CSS Loader (DeckThemes/SDH-CssLoader)

### 1. Fixes on `main` are not released

**What happens:** Display fixes such as commit [`b1bc683`](https://github.com/DeckThemes/SDH-CssLoader/commit/b1bc683e2d81c95c36265d9078e29ac64abebfb9) are on `main`, but the newest release is v2.1.2 from July 2024. Store users cannot get the fixes.

**Evidence:**
- `gh release list -R DeckThemes/SDH-CssLoader` shows v2.1.2 (2024-07-07) as the latest release.
- We asked for a release in [#129](https://github.com/DeckThemes/SDH-CssLoader/issues/129) on 29 September 2026. It is still open. Another user replied with their own fork build, which shows that other people have the same need.

### 2. After a restart, the first "turn theme off" does not remove the theme

**What happens:** After CSS Loader restarts (for example, after an update or a Decky restart), you turn a theme off, but its CSS stays on the screen.

**Why:** At start, upstream loads themes before it connects to Steam's pages ([main.py#L229-L243](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L229-L243)). Each new `Inject` starts with empty style-ID lists ([css_inject.py#L45-L54](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_inject.py#L45-L54)). The page still has the old styles and the `test_css_loaded` marker, so the health check does not inject again ([css_browserhook.py#L89-L107](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_browserhook.py#L89-L107)). When you turn the theme off, `remove()` sees an empty ID list and returns at once. It does not remove the CSS and does not set `enabled = False`:

```python
# css_inject.py L128-L131
async def remove(self) -> Result:
    for tab_name in self.tabs:
        if (len(self.uuids[tab_name]) <= 0):
            return Result(True) # this is kind of cheating but
```

**Test:** Our Rust port had the same logic before the fix. On the Steam Deck VM the problem occurred in 3 of 3 runs before the fix and 0 of 3 after ([rc.3 release notes](https://github.com/beallio/SDH-CssLoader/releases/tag/v2.1.4-rust.1-rc.3)). We did not repeat this test on Python CSS Loader 2.1.4.

### 3. Installed Themes list in Settings is empty

**What happens:** The Installed Themes list in CSS Loader settings stays empty until you open the CSS Loader panel in Quick Access once.

**Why:** The Settings page shows `localThemeList` from shared state but never loads it ([ThemeSettings.tsx#L12-L31](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/src/pages/settings/ThemeSettings.tsx#L12-L31)). Only the Quick Access panel and the theme browser load the list when they open.

**Test:** On the VM, the problem occurred in 2 of 2 runs before the fix and 0 of 3 after. The rc.3 release notes record that it "also happened in 2.1.4" ([rc.3 release notes](https://github.com/beallio/SDH-CssLoader/releases/tag/v2.1.4-rust.1-rc.3)).

### 4. A removed stylesheet is not put back

**What happens:** If Steam removes one theme stylesheet from a page but leaves the rest, CSS Loader does not repair it. Part of the theme disappears until the page reloads.

**Why:** The health check runs every 3 seconds, but it only looks for the `test_css_loaded` marker. It does not check each stylesheet ([css_browserhook.py#L89-L107](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_browserhook.py#L89-L107), [#L403-L411](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_browserhook.py#L403-L411)).

**Test:** Source only. We did not see this occur on a device.

### 5. Themes with the same priority can apply in a random order

**What happens:** When two themes have the same priority, the theme that wins can be different on different systems, or after the folders change.

**Why:** Upstream reads theme folders with `listdir()` and does not sort them ([css_loader.py#L299](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_loader.py#L299)). Python documents the `listdir()` order as arbitrary.

**Test:** Source only.

### 6. A bad mapping download replaces the last good mapping file

**What happens:** Mapping files tell themes the new Steam class names after a Steam update. If the server sends a broken file, CSS Loader saves it over the good copy. Themes can then break after the next restart.

**Why:** Upstream only checks that the response is not empty. Then it writes the text to `css_translations.json` and only after that tries to read it ([main.py#L55-L66](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L55-L66)):

```python
# main.py L58-L64
if len(text.strip()) <= 0:
    raise Exception("Empty response")

with open(css_translations_path, "w", encoding="utf-8") as fp:
    fp.write(text)

SUCCESSFUL_FETCH_THIS_RUN = True
```

If the file is valid JSON with the wrong shape, `initialize_class_mappings()` clears the mappings in memory first and fails part way ([css_inject.py#L26-L32](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/css_inject.py#L26-L32)). Because `SUCCESSFUL_FETCH_THIS_RUN` is already `True`, it does not try again.

**Test:** Source only. Our fix checks the new file first and keeps the old file if the check fails. A backend test covers this.

### 7. Mapping updates stop after the first good download

**What happens:** CSS Loader gets new mappings once each time it starts. If Steam updates while the Deck stays on, CSS Loader does not get the new mappings until it restarts.

**Why:** Upstream starts a loop that runs every 60 seconds ([main.py#L204-L212](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L204-L212)). But after one good download, each run returns at once ([main.py#L33-L34](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L33-L34)). The flag is reset only when you change the mapping branch in Settings.

**Test:** Source only.

### 8. Mapping downloads turn off TLS certificate checks

**What happens:** CSS Loader does not check that it is talking to the real mapping server. A network attacker could send false mappings.

**Why:** The download uses `ssl=False` ([main.py#L53](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L53)):

```python
aiohttp.TCPConnector(ssl=False, use_dns_cache=False)
```

**Test:** Source only. Our Rust client uses normal certificate checks.

### 9. Mapping downloads do not use ETags

**What happens:** Each time CSS Loader starts, it downloads the full mapping file again, even when the file did not change.

**Why:** Upstream does not save the server's ETag, does not send `If-None-Match`, and does not handle HTTP 304 ([main.py#L52-L67](https://github.com/DeckThemes/SDH-CssLoader/blob/295150180e278fac6c3f45e2295f1ff1f28f92f8/main.py#L52-L67)).

**Test (21 October 2026):** We sent live requests to both endpoints.

| Endpoint | Full size | With gzip | When unchanged, with ETag (HTTP 304) |
|---|---:|---:|---:|
| [stable.json](https://api.deckthemes.com/stable.json) | 2,579,874 bytes | 629,782 bytes | 0 bytes |
| [beta.json](https://api.deckthemes.com/beta.json) | 2,579,874 bytes | 629,782 bytes | 0 bytes |

- The server sends ETags and replies 304 when the file did not change.
- Repeated requests with upstream's own client (`aiohttp==3.8.1`, same settings) sent no `If-None-Match` and got the full file (HTTP 200) each time.
- **Gzip is not a problem.** The server and upstream's client already use gzip.

We reported this as [#131](https://github.com/DeckThemes/SDH-CssLoader/issues/131).

---

## Decky Loader (SteamDeckHomebrew/decky-loader 3.3.0)

All three problems below were seen on a SteamOS VM that ran the standard Decky Loader 3.3.0 with our CSS Loader. We wrote reply drafts with more logs. They are untracked files in the decky-loader repository root and are **not posted yet**: `issue-993-comment.md`, `issue-679-comment.md` and `issue-975-comment.md`.

### 10. A local ZIP update stops halfway with no error ([#993](https://github.com/SteamDeckHomebrew/decky-loader/issues/993))

**What happens:** You install an update from a ZIP whose file name is not the plugin name (for example `SDH-CssLoader-2.1.4-rust.1-rc.6.zip` for the plugin `CSS Loader`). Decky does not stop the old plugin. It extracts over the running plugin folder and stops at the first running program file. Nothing is logged. The plugin is left half updated, and the old version keeps running.

**Why:** `_install()` decides "already installed" from the name that the frontend sends. For a local ZIP, that name is the file name ([store.tsx#L115-L118](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/frontend/src/store.tsx#L115-L118), [browser.py#L179-L187](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/backend/decky_loader/browser.py#L179-L187)). Decky reads the real name from `plugin.json` later, but does not check again ([browser.py#L232-L257](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/backend/decky_loader/browser.py#L232-L257)).

**Evidence:**

The loader log ends here:

```text
[browser][INFO]: Installing SDH-CssLoader-2.1.4-rust.1-rc.6 from local ZIP file (Version: dev)
[browser][INFO]: Extracted plugin name from SDH-CssLoader/plugin.json: CSS Loader
```

`main.py` and `package.json` were new, but `bin/backend` was still the old file. Writing to the running backend gives the error that the extraction hits:

```text
$ python3 -c 'open("/home/deck/homebrew-upstream/plugins/SDH-CssLoader/bin/backend", "r+b")'
OSError: [Errno 26] Text file busy: '/home/deck/homebrew-upstream/plugins/SDH-CssLoader/bin/backend'
```

The same ZIP renamed to `CSS Loader.zip` installs correctly. When an update with a mismatched name succeeds, Decky also treats it as a new install and adds the plugin to `pluginOrder` a second time:

```text
pluginOrder before: ["CSS Loader"]
pluginOrder after:  ["CSS Loader","CSS Loader"]
```

**Our workaround:** On the standard loader, our `main.py` shim now runs a copy of the backend, so the packaged file is never busy ([`2f18550`](https://github.com/beallio/SDH-CssLoader/commit/2f18550), shipped in rc.7). With the fix, rc.7 installed correctly with its normal file name. The duplicate `pluginOrder` entry still occurs.

### 11. A reinstall removes the plugin from `pluginOrder` ([#679](https://github.com/SteamDeckHomebrew/decky-loader/issues/679))

**What happens:** After you reinstall or update a plugin, it is no longer in the plugin order list.

**Evidence:** Before a reinstall from a local ZIP, `settings/loader.json` had `"pluginOrder": ["CSS Loader"]`. After the reinstall, it had `"pluginOrder": []`.

```text
[browser][INFO]: Installing CSS Loader from local ZIP file (Version: dev)
[browser][INFO]: Extracted plugin name from SDH-CssLoader/plugin.json: CSS Loader
[browser][INFO]: uninstalling CSS Loader
[plugin][INFO]: Plugin CSS Loader (v2.1.4-rust.1-rc.6) has been stopped in 0.1s
[browser][INFO]: Installed CSS Loader (Version: dev)
```

**Why:** `_install()` saves the order before the uninstall ([browser.py#L189-L190](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/backend/decky_loader/browser.py#L189-L190)). The uninstall removes the plugin from the order ([browser.py#L347-L351](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/backend/decky_loader/browser.py#L347-L351)). The saved order is written back only for new installs ([browser.py#L291-L295](https://github.com/SteamDeckHomebrew/decky-loader/blob/v3.3.0/backend/decky_loader/browser.py#L291-L295)).

**Our workaround:** None in the plugin. We fixed `pluginOrder` by hand on the VM.

### 12. Plugin stops get SIGKILLed ([#975](https://github.com/SteamDeckHomebrew/decky-loader/issues/975))

**What happens:** When Decky stops a plugin, the plugin's worker process sometimes uses a full CPU core until Decky kills it after 5 seconds. The plugin's `_unload` and `_uninstall` never run. For CSS Loader, this can leave the backend copy (6.7 MB) behind after an uninstall.

**How often (one day of tests, from the loader journal):**

| Kind of stop | SIGKILLed after 5 s |
|---|---:|
| Update, reinstall or uninstall | 7 of 21 |
| Other stops (restart after install, reload, Decky shutdown) | 1 of 34 |
| Python CSS Loader 2.1.4, same kinds of stop | 0 of 12 |

**Evidence:** The log of a killed stop has no unload lines:

```text
16:40:13.259 [browser][INFO]: uninstalling CSS Loader
16:40:13.259 [plugin][INFO]: Shutting down CSS Loader (v2.1.4-rust.1-rc.7)
16:40:13.261 [plugin][INFO]: Stopping response listener for CSS Loader (v2.1.4-rust.1-rc.7)
16:40:18.278 [plugin][WARNING]: Plugin CSS Loader (v2.1.4-rust.1-rc.7) still alive 5 seconds after stop request! Sending SIGKILL!
16:40:18.379 [plugin][INFO]: Plugin CSS Loader (v2.1.4-rust.1-rc.7) has been stopped in 5.1s
```

Samples of `/proc/<pid>/stat` showed the worker in state `R` at about 100 CPU ticks per second until the kill. A `faulthandler` traceback showed where it spins:

```text
  File "asyncio/streams.py", line 691 in readuntil
  File "decky_loader/localplatform/localsocket.py", line 90 in _read_single_line
  File "decky_loader/localplatform/localsocket.py", line 125 in _listen_for_method_call
```

**Why:** When Decky closes the socket, `_read_single_line` returns at once at end of file, again and again, so the event loop never runs the stop code.

**Our workaround:** The shim replaces `_read_single_line` inside the worker, so it waits at end of file instead of returning at once ([`646d7fd`](https://github.com/beallio/SDH-CssLoader/commit/646d7fd), shipped in rc.8). After the fix, 9 of 9 uninstall-path stops took 0.1 s and logged `Uninstalled CSS Loader`. Open PR [#972](https://github.com/SteamDeckHomebrew/decky-loader/pull/972) makes the same change in Decky. Remove the patch when #972 is released.

---

## CSS Loader mappings (DeckThemes/CSSLoader-Mappings)

### 13. The feeds translate Steam's plain (literal) class names

**What happens:** Most Steam classes are hashed names such as `enD9-bmgGhA-`, and the feeds map old names to the new hashes. But some Steam elements also carry a plain, unhashed class, such as `Launch` or `SVGIcon_DialogCheck`. Themes can use these plain classes directly. The feeds also contain the same words as old names of hashed classes. So CSS Loader rewrites a theme's `.Launch` rule to a hash, and the rule leaves the element that the theme author meant.

**Why:** The old lists start with the bare property name of each module (for example `Launch`). The pipeline does not check whether Steam's own CSS uses that word as a plain class in the same build.

**Evidence (live feeds, 2026-12-19; Steam client 1797451042):**

- Steam's CSS in this build uses 2,282 plain class names. 90 of them are also old names in the mapping history.
- The DeckThemes 2.1 feeds and the 2.2 `mappings.json` translate all 28 of these names that catalog themes use (19 of 323 catalog themes; the count includes patch options and CSS comments, so it is an upper limit).
- Results of the translation, checked in Steam's code and, where we could open the screen, on a SteamOS VM:

| Name | Themes | Translated to | Effect |
|---|---|---|---|
| `Launch` | 9 (for example Catppuccin, Colored Toggles) | `_3SOZx…` | Removed class: the rule matches nothing |
| `SVGIcon_DialogCheck` | 4 (Float, Metro by Rose, Outrun Theme, Windows 95 for Deck) | `_3ccByQf…` | Removed class: the rule matches nothing |
| `OverlayTimer` | 1 | `_2iKbt7g…` | Removed class. VM: the plain class is on the overlay timer window |
| `Discounted` (2.1 feed only) | 1 | `w775QgXX…` | Removed class. The 2.2 file maps it to a current class on the same element |
| `KeyTheme_Enter` | 2 (Float, Srcery) | `XAg5S4OXHfs-` | Class of every keyboard key: an Enter-key rule styles all 59 keys. Float's CSS has a comment about this |
| `Destructive` | 2 (Float, NXE Deck) | context-menu class | Steam code: the plain class is on warning dialogs and the controller configurator's Remove button; the hash is on red context-menu items |
| `v6` | 2 (Windows 95 for Deck, Deck Store - Obsidian) | hash on no element | VM: the plain class is on the `<body>` of Steam Store pages; the store-page rules stop working |
| `Off`, `Pinned`, `SearchActive`, `compactView`, `playerName` | Desktop themes (Metro by Rose, 2013 Inspired Steam UI) | other elements | VM: the hash is on a different element than the plain class |
| `Microphone`, `playerNickname`, `watchingbroadcast` | Metro by Rose (`Microphone` also 2013 Inspired Steam UI) | other elements | Steam code: the hash is on the broadcast microphone icon, the friend-card nickname and the broadcast info line; the plain classes are on other elements (`Microphone` on none) |
| `SVGIcon_Lock`, `SVGIcon_Video`, `mentionSearchMatch`, `subtitle` | Metro by Rose, Windows 95 for Deck | hash on no element | Steam code: the hash appears only in CSS, so the rule matches nothing |
| `AudioLines` | Metro by Rose, 2013 Inspired Steam UI | hash on no element | Steam code: neither the plain class nor the hash is on any element |
| `SliderControlPanelGroup`, `avatarFrame`, `SliderTrack`, `SliderControl` | 1 to 3 each | same element | No change on screen (VM) |
| `EventEditorTextTitle` | Windows 95 for Deck | same element | Steam code only: no change on screen |
| `chatEntryControls`, `chatTextarea`, `richPresenceContainer` | Metro by Rose | current hash | The translation helps: Steam's CSS still has the word, but no element carries it |

**Suggested fix:** For each build, collect the class names that Steam's CSS uses but that its modules do not export, and do not translate them in that build. steamui-watch does this with per-build `webpack-literals` lists.

**Test limits:** Of the 22 names used by one or two themes, we saw 10 on the VM. For the other 12, the result comes from Steam's code only:
- 8 need a friend, a chat, voice or a broadcast, and the test account has no friends: `AudioLines`, `Microphone`, `chatEntryControls`, `chatTextarea`, `mentionSearchMatch`, `playerNickname`, `subtitle`, `watchingbroadcast`.
- `Destructive`: the confirmation dialogs we could open do not use it, and the Remove Icon button needs a real Deck or Steam Controller (the VM has a virtual Xbox 360 controller).
- `EventEditorTextTitle`: the event editor is not part of the Steam client.
- `SVGIcon_Lock`, `SVGIcon_Video`: no screen we could reach showed these icons.

We did not run the 19 themes against the DeckThemes feeds on a device.

### 14. Stable and beta feeds differ on the same Steam build

**What happens:** On 2026-12-18, Steam stable and beta were both build 1797451042, with the same `steamui_websrc_all.zip` file. The DeckThemes `stable.json` and `beta.json` still differed in 52 lists. So a theme can look different on the two branches of the same Steam client.

**Test limits:** We did not check which of the two values is correct for each of the 52 lists.

### 15. Fewer theme class names reach a current Steam class

**What happens:** Theme class names that point to an old Steam class are translated less often than in the steamui-watch feeds.

**Evidence (2026-12-18, 2.1 loader rules, Steam client 1797451042):**

| | DeckThemes | steamui-watch |
|---|---:|---:|
| Catalog theme class names that reach a current class (of 10,990) | 9,485 | 10,759 |
| Themes where this feed resolves more names | 0 | 106 |
| Current hashed classes covered (of 11,117) | 9,936 | 10,600 |
| Steam releases in the history | 35 | 56 |

**A cause we found in the shared old data:** the old runtime "Save Mappings" dumps left out modules that the Steam bundles contained. This broke module histories. We proved it with 22 SHA-verified Deck bundles and fixed it in steamui-watch [#62](https://github.com/beallio/steamui-watch/pull/62). We did not check whether upstream's rewritten pipeline still has the same gap.

### 20. Some names resolve to the class of a different property or module

**What happens:** For some theme class names, the feed gives a current class that belongs to a different property of the same module (twin swap), or to a different module. A theme rule then styles the wrong element, or no element.

**Evidence (`python3 -m mappings emit` at [`4f3eb14`](https://github.com/DeckThemes/CSSLoader-Mappings/commit/4f3eb14002b70f727913132b1beab1de9bf06051), 2.1 loader rules, Steam client 1797451042, checked 2026-12-20):** the upstream and steamui-watch `stable.json` give different current classes for 75 names (18 class pairs). For each pair, the Valve bundle supports the steamui-watch class:

| Names | DeckThemes gives | Evidence |
|---|---|---|
| `library_PreloadThrobber`, `library_IsResizingLeftList`, `library_LibraryContextMenu` and the `basiclibrary_*` twins | The other library module's class | CSS `.vkanknXlxnc-.RwxfguS9Nxc-` and `.vkanknXlxnc-.sDmc15GVHK8-` put these classes on the library container. JS: ``rWn=`vkanknXlxnc-`,iWn=`fXk6dtUE8Qc-` `` and ``bIsResizingGamesList&&`sDmc15GVHK8-` ``. Both feeds give `library_LibraryWindowDivider` the same class, and CSS `.sDmc15GVHK8- .O6-bj2KvXcU-` ties it to the `IsResizingLeftList` class that DeckThemes gives to `basiclibrary` |
| `footericons_Foreground`; media `LeftGroup`/`RightGroup`; `CameraResetIcon`/`TurnCameraIcon` | The twin property's class | JS declares the classes in the order of the module's Webpack keys. For the camera icons, CSS has one shared rule, so this order is the only evidence |
| Recording icon `Inner` (`B70ft0fskXDtxOVqwbNFW`) | `Outer` | JS keeps the object ``{…,Outer:c,Inner:l}`` with ``l=`_7O2TjU8g3-k-` ``; Webpack dump 1794536281 has the old name as `Inner` |
| `ConfigTitleRow` and `CategoriesCtn` | Each other's class | Each class is declared in JS with its own module's classes |
| `PageableContainer`, `eventreminder_FlexColumnContainer`, `loyaltyrewarditemembed_Ctn`, `Center`, `Done` | A class of another module | The steamui-watch class is declared in JS with the module's other classes, or used in its component. The `PageableContainer` class from DeckThemes is not in the JS |
| `_2Cap9kDsIiQhd0jROKcZh1` | `WorkshopContainer` | Webpack dump 1794536281: this name was `SummaryHeading` of module 94618 |

**One more swap (checked 2026-12-22):** The non-Steam shortcut section (module 17914) and the offline section (module 79390) of the game page have the same CSS rules, and DeckThemes gives each section the other section's classes. All of its Vite build files have this swap, and so does the new beta build 1797911173 in the open pull request [#6](https://github.com/DeckThemes/CSSLoader-Mappings/pull/6). The table above does not include it.

| Name | DeckThemes gives | Correct class | Evidence |
|---|---|---|---|
| `appdetailssectionnonsteam_Body` | `_5UPRr10HRlY-` | `Mt-q5bmB8q4-` | JS: this class is on the element with the text `#AppDetails_Shortcut_Explanation`. In Webpack build 1794536281, that element had `Body` of module 17914 |
| `appdetailssectionoffline_OfflineSectionBody` | `Mt-q5bmB8q4-` | `_5UPRr10HRlY-` | JS: this class is on the element with the text `#AppDetails_InOfflineMode`. In Webpack build 1794536281, that element had `OfflineSectionBody` of module 79390 |
| `appdetailssectionnonsteam_OfflineButton` | `h7VTB2G0C50-` | `rR04UpTVfEE-` | CSS: `.Mt-q5bmB8q4- .rR04UpTVfEE-`, so it is in the non-Steam section |
| `appdetailssectionoffline_OfflineButton` | `rR04UpTVfEE-` | `h7VTB2G0C50-` | CSS: `._5UPRr10HRlY- .h7VTB2G0C50-`. JS: the "Go online" button (`#AppDetails_GoOnline`) |

`InnerContainer` of the two modules is probably swapped too. The only evidence is the order of the CSS rules: `BiZn5hBULZE-` comes directly after the non-Steam rules, and `_6ZyOLEvKerI-` after the offline rules. steamui-watch maps all four names to the correct classes since [#76](https://github.com/beallio/steamui-watch/pull/76).

**Test limits:** Pipeline output, not the live feeds. Only steamui-watch's own dumps say which property each current class belongs to. The independent evidence is the CSS selectors, JS declarations and old Webpack dumps in the table. We did not check these elements on a device.

---

## CSS Loader 2.2 (DeckThemes/SDH-CssLoader `dev`)

The 2.2 format is not released. These problems are in the `dev` branch at `4a10c2d`.

### 16. The 2.2 resolver can change a class that the current build uses

**What happens:** For each property, the resolver maps every older value in its history to the selected class ([css_mappings.py#L52-L59](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L52-L59)). It never checks if an older value is a class that the selected build still uses, for another property or as a plain class. The last module in the file wins.

**Evidence:** We read the steamui-watch `mappings.json` with upstream's rules at build 1797451042. Before we fixed our history data, the result changed 8 current classes into their twin module's class, and it translated 90 plain Steam classes. Upstream's own feed translates plain classes too (problem 13).

**Suggested fix:** Do not translate a class name that any property selects at the target build, or that is a plain class in that build.

### 17. Version lookup edge cases

**What happens:**
- An exact version key wins even when that build is listed only for the other branch ([css_mappings.py#L149-L161](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L149-L161)).
- A property with no same-branch match uses the last value in JSON order ([css_mappings.py#L42-L50](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L42-L50)). That can be a value from the other branch, a newer build or an old seed.
- If the client is older than every build of its branch and has no exact match, the whole load fails.

**Test limits:** Source only. Our fork keeps the same lookup for compatibility, and adds the selected build's own literal list when the build is on the other branch.

### 18. Mappings are not resolved again while CSS Loader runs

**What happens:** CSS Loader reads the Steam version from `console_log.txt` ([css_utils.py#L179-L187](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_utils.py#L179-L187)) and resolves the mappings at start and after each successful download. A Steam restart, as after a Steam update, does not restart Decky or CSS Loader (we saw this on the VM), so the mappings stay on the old build. Changing the branch setting only saves the value ([theme-store.ts#L752-L761](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/src/backend/state/theme-store.ts#L752-L761)), and the QAM Refresh button reloads themes, not mappings.

**Note:** the Big Picture page URL has the client build in its `PACKAGE_CL` parameter. On the VM it matched `console_log.txt`, `SystemInfo.nSteamVersion` and the installed manifest.

**Test limits:** Source only, except the restart observation.

### 19. Problems 6 to 8 are still in the 2.2 code, and there is no fallback

**What happens:**
- A non-empty HTTP 200 response is written over the cache before it is checked, and the success flag is set first, so a bad file stops the retries ([css_mappings.py#L213-L222](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L213-L222)). This is problem 6.
- The download loop stops after the first successful download ([css_mappings.py#L227-L234](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L227-L234)). This is problem 7.
- The download turns off TLS certificate checks ([css_mappings.py#L204-L210](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L204-L210)). This is problem 8.
- If the 2.2 file cannot be loaded, CSS Loader keeps the earlier map, which is empty at first. It has no reader for the 2.1 lists ([css_mappings.py#L86-L95](https://github.com/DeckThemes/SDH-CssLoader/blob/4a10c2d79ae15d37b6849b1172cc1edcee4818ae/css_mappings.py#L86-L95)).

**Test limits:** Source only.

---

## Not confirmed upstream

- **After a local ZIP update, the plugin's settings page shows the old frontend.** On 2026-12-18 we updated CSS Loader from 2.1.4-rust.1-rc.13 to 2.1.4-rust.2 through Install Plugin from ZIP File. The settings page did not show the new Mapping format setting, even after we selected the plugin again. A normal Steam restart fixed it. The VM ran beallio's Decky Loader Rust fork (a 9.3 MB `PluginLoader` binary [INFERENCE: from the deployed file]), so check standard Decky Loader before you report this upstream.

## Limits

- Problems 4 to 8 and 17 to 19 come from reading the source. We did not make them occur on a device.
- Problems 13 to 15 use the live DeckThemes feeds on the dates given. Problem 20 uses the pipeline output at `4f3eb14`. The feeds change, so check them again before you report.
- For problem 2, the before-and-after test used our Rust port, which had the same logic. We did not test Python CSS Loader 2.1.4 for it.
- All device tests used a SteamOS VM, not a real Steam Deck.
