# iOS app

SwiftUI, Swift Playgrounds on an iPad; no Mac, no Xcode. Shared behaviour: `../../CLAUDE.md`, `../../spec/`. Commands run from this folder.

- Five files in `Sources/`, no subfolders. A new feature goes into the file of its kind. `Library.swift` has the shared behaviour and its tests, Foundation only.
- Test on Linux (runs `../../spec/cases.json`; another path as an argument runs other cases):
  `swiftc -parse-as-library Sources/Library.swift -o /tmp/illust-shelf-spec && /tmp/illust-shelf-spec`
- `xtool dev build` in `..` builds the whole app on Linux. It needs xtool's iOS SDK (`xtool sdk install`). `just ios-xcode` builds this project as Playgrounds does, on macOS and in CI. Running the app needs the iPad: say what has not been checked there.
- iOS 26, Swift 5 mode, English UI.

## Environment

- Syncthing shares `ios/` with the iPad; `../.stignore` keeps Playgrounds' build files there. Nothing in the app may need a file outside this folder.
- `Package.swift` is Playgrounds': change it only as its settings would, except `additionalInfoPlistContentFilePath: "Info.plist"`. One target, `path: "."`. No packages, no extensions.
- `../Package.swift` and `../xtool.yml` are xtool's, kept off the iPad by `../.stignore`. Keep their platform, language mode, features, and bundle ID in step with Playgrounds'.
- `Info.plist` sets only `ITSAppUsesNonExemptEncryption` = `false`. Playgrounds may drop the line that merges it: nothing may depend on it.
- `*.sync-conflict-*` files in `Sources/` cause "invalid redeclaration": delete them.

## Library

- JSON is parsed by hand: `JSONSerialization` turns `1.0` into `1` (read-only by the spec), loses key order, and differs on Linux.
- IDs are compared part by part, by bytes, so all apps order them alike. The folder's path changes on iOS: keep it as a bookmark.
- Thumbnails are made as tiles come into view, in `Caches/thumbs/<cacheID>/`; each chosen folder gets a new cache.
- Adding sets the copy's modification time to now: `copyItem` keeps the original's.
- Removing deletes: iOS has no trash for the user's folders.

## UI

- Follow Photos, native SwiftUI only. Two tabs, Library and Search; Search shows a shelf of tags per namespace before anything is typed.
- Search fields are under the navigation bar (`.navigationBarDrawer`). With the tab bar at the bottom, Search is an ordinary tab: `role: .search` would turn the tab bar into the field.
- First pages use `.inlineLarge`: `.large` leaves the button row empty on an iPhone.
- Each tab is a `Stack` with its own `Router`; only `Stack` turns a `Route` into a view. The viewer is a full screen cover (`Router.viewing`), not a page: hiding the tab bar on an iPad moves the image after it appears. Tag pages follow a rename through `Shelf.retagged`.
- The viewer pages with `UIPageViewController` (`Pager`): a paging `ScrollView` stops between pages on resize, and a `TabView` does outside the safe area. Its pages are hosted outside the view tree, so the bars hide through a binding. Zoom is a `UIScrollView`, so paging takes over at the edge.
- Info is an `.inspector`, made anew per image; it reads the sidecar again when it appears.
- Galleries refresh only on a search, a reload (`Shelf.generation`), or another tag.
- Every way of adding ends in `Shelf.add(files:)`. What decodes but has another extension, such as HEIC, is added as PNG. Present pickers from the page: from a toolbar menu they do not appear.
- The rename alert and remove confirmation are on `RootView`, shared by every page of tags.
- Never change a field's text while the user types: it breaks input methods.
