# Test both apps against the spec
test: gtk-test ios-test

# Test the GNOME app, including spec/cases.json, and run clippy
gtk-test:
    cd gtk && cargo test && cargo clippy --all-targets

# Format the GNOME app
gtk-fmt:
    cd gtk && cargo fmt

# Run the GNOME app
gtk-run:
    cd gtk && cargo run

# Install the GNOME app with its icon and desktop entry
gtk-install prefix="~/.local":
    if [ -d gtk/build ]; then meson configure gtk/build --prefix {{prefix}}; else meson setup gtk/build gtk --prefix {{prefix}}; fi
    meson install -C gtk/build

# Test the iOS app's library against spec/cases.json on Linux
ios-test:
    swiftc -parse-as-library ios/IllustShelfApp.swiftpm/Sources/Library.swift -o /tmp/illust-shelf-spec && /tmp/illust-shelf-spec

# Build the iOS app with xtool, into ios-xtool/xtool/
ios-xtool:
    cd ios-xtool && xtool dev build

# Build the Playgrounds project with Xcode, as the iPad does (macOS only)
ios-xcode:
    cd ios/IllustShelfApp.swiftpm && xcodebuild build -scheme "Illust Shelf" -destination generic/platform=iOS CODE_SIGNING_ALLOWED=NO
