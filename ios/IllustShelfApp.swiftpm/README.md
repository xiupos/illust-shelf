# Illust Shelf for iPhone and iPad

The iOS and iPadOS app of [Illust Shelf](../..), a file-based illustration library.

## Usage

Choose a folder of images, for example one that a sync app keeps up to date. The app reads the images under it, at any depth.

- **Library** shows every image, newest first. Add images with +, or drop them on it; they are copied into the folder. Pull down to reload after the folder has changed.
- **Search** shows the tags in use by namespace (`creator:Name` is under Creator) until you type, then the tags and the images whose title, note, or tags match. Touch and hold a tag, or use the menu of its page, to rename or remove it on every image.
- **Sets.** Images with a `set:` tag, such as the pages of one work, are one tile, with their number on it. Tap it to see the first page and swipe through the others; its tag, in Info, shows them all.
- **Tap an image** to look at it: swipe for the next, pinch or double tap to zoom, tap to hide the bars. Info (ⓘ) edits its title, note, tags, and sources, and saves as you type.

With a keyboard: ⌘R reloads, ⌘O chooses a folder, ⌘V pastes an image; while looking at an image, ← and → page, ⌘I shows Info, ⌘⌫ deletes it, and Esc closes it.

## Building

This folder, `IllustShelfApp.swiftpm`, is a Swift Playgrounds project. Copy it to an iPad as it is (iPadOS 26 or later), then open it in Swift Playgrounds and run it. It has no dependencies.
