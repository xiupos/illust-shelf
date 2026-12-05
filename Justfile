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

# Bundle the GNOME app into dist/, with flatpak-builder and GNOME's SDK
gtk-flatpak:
    flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
    flatpak-builder --user --force-clean --disable-rofiles-fuse --install-deps-from=flathub --state-dir=build/flatpak/state --repo=build/flatpak/repo build/flatpak/app gtk/net.xiupos.IllustShelf.Gtk.yml
    mkdir -p dist && flatpak build-bundle build/flatpak/repo dist/net.xiupos.IllustShelf.Gtk.flatpak net.xiupos.IllustShelf.Gtk

# Package the GNOME app as a .deb into dist/; it needs what this Debian or Ubuntu has, or newer
gtk-deb:
    #!/usr/bin/env bash
    set -euo pipefail
    rm -rf build/deb && mkdir -p build/deb/debian build/deb/root/DEBIAN dist
    meson setup build/deb/meson gtk --prefix=/usr --buildtype=release
    DESTDIR="$PWD/build/deb/root" meson install -C build/deb/meson
    # A stub, as dpkg-shlibdeps reads debian/control
    printf 'Source: illust-shelf\n\nPackage: illust-shelf\nArchitecture: any\n' > build/deb/debian/control
    depends=$(cd build/deb && dpkg-shlibdeps -O root/usr/bin/* | sed 's/^shlibs:Depends=//')
    arch=$(dpkg --print-architecture)
    cat > build/deb/root/DEBIAN/control <<EOF
    Package: illust-shelf
    Version: {{version}}-1
    Architecture: $arch
    Maintainer: xiupos <me@xiupos.net>
    Depends: $depends
    Homepage: https://github.com/xiupos/illust-shelf
    Description: Browse and organize illustrations with tags
    EOF
    dpkg-deb --root-owner-group --build build/deb/root dist/illust-shelf_{{version}}-1_$arch.deb

# Test the iOS app's library against spec/cases.json on Linux
ios-test:
    swiftc -parse-as-library ios/IllustShelfApp.swiftpm/Sources/Library.swift -o /tmp/illust-shelf-spec && /tmp/illust-shelf-spec

# Build the iOS app with xtool, into ios-xtool/xtool/
ios-xtool:
    cd ios-xtool && xtool dev build

# Build the Playgrounds project with Xcode, as the iPad does (macOS only)
ios-xcode:
    cd ios/IllustShelfApp.swiftpm && xcodebuild build -scheme "Illust Shelf" -destination generic/platform=iOS CODE_SIGNING_ALLOWED=NO

# Build an unsigned .ipa, for sideloading, into dist/ (macOS only)
ios-ipa:
    #!/usr/bin/env bash
    set -euo pipefail
    root=$PWD
    rm -rf build/ios && mkdir -p build/ios/Payload dist
    cd ios/IllustShelfApp.swiftpm
    xcodebuild archive -scheme "Illust Shelf" -destination generic/platform=iOS -archivePath "$root/build/ios/IllustShelf.xcarchive" CODE_SIGNING_ALLOWED=NO
    cd "$root/build/ios"
    cp -R IllustShelf.xcarchive/Products/Applications/*.app Payload/
    zip -qr "$root/dist/IllustShelf.ipa" Payload

version := `sed -n "s/^project('illust-shelf-gtk', version: '\\([^']*\\)'.*/\\1/p" gtk/meson.build`
