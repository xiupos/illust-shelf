# Check both apps against the spec
test: gtk-test ios-test

# The GNOME app's tests, including spec/cases.json, and clippy
gtk-test:
    cd gtk && cargo test && cargo clippy --all-targets

# The iOS app's library, run against spec/cases.json on Linux
ios-test:
    swiftc -parse-as-library ios/IllustShelfApp.swiftpm/Sources/Library.swift -o /tmp/illust-shelf-spec && /tmp/illust-shelf-spec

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
