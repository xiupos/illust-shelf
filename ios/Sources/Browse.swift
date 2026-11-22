// The pages that list things: galleries of images, and tags

import SwiftUI

// MARK: - Gallery

/// A grid of the images with `tag` (all if nil) that match `query`, under `header`: a tile for
/// each image, or for the images of a set, which shows how many. A tile opens its cover, and the
/// viewer pages through all the images, the pages of sets too. The list is made again only by a
/// search, a reload, or another tag, so that editing an image does not reorder or refilter it
struct Gallery<Header: View>: View {
    let tag: String?
    let query: String
    /// Whether to say so when nothing matches `query`
    var noResults = true
    @ViewBuilder var header: Header

    @Environment(Shelf.self) private var shelf
    @Environment(Router.self) private var router
    @AppStorage("tileSize") private var tileSize = TileSize.medium
    /// Each the IDs of a tile's images; the first is its cover
    @State private var entries: [[String]] = []
    /// The cover of the tile the user is asked about deleting
    @State private var deleting: String?

    var body: some View {
        // Images removed since the list was made are left out
        let shown = entries.map { $0.filter { shelf.library.get($0) != nil } }.filter { !$0.isEmpty }
        let all = shown.flatMap { $0 }
        ScrollView {
            header
            LazyVGrid(columns: [GridItem(.adaptive(minimum: tileSize.minimum), spacing: 2)], spacing: 2) {
                ForEach(shown, id: \.self) { ids in
                    let cover = ids[0]
                    Button {
                        router.view(cover, in: all)
                    } label: {
                        Thumbnail(id: cover)
                            .overlay(alignment: .topTrailing) {
                                if ids.count > 1 {
                                    Text("\(ids.count)")
                                        .font(.caption.bold())
                                        .padding(.horizontal, 7)
                                        .padding(.vertical, 2)
                                        .background(.black.opacity(0.6), in: .capsule)
                                        .foregroundStyle(.white)
                                        .padding(6)
                                }
                            }
                    }
                    .buttonStyle(.plain)
                    .zoomSource(cover)
                    .contextMenu {
                        ShareLink(items: ids.map { shelf.library.file($0) })
                        Button("Delete", systemImage: "trash", role: .destructive) { deleting = cover }
                    }
                    .confirmsDeleting(Binding { deleting == cover } set: { if !$0 { deleting = nil } },
                                      count: ids.count) {
                        for id in ids {
                            guard shelf.remove(id) else { break }
                        }
                    }
                }
            }
        }
        .overlay {
            if noResults && shown.isEmpty && !query.trimmed.isEmpty {
                ContentUnavailableView.search(text: query.trimmed)
            }
        }
        .task(id: Listing(generation: shelf.generation, tag: tag, query: query)) {
            entries = shelf.library.entries(tag: tag, query: query)
        }
    }

    /// What a gallery lists. It lists again when this changes
    private struct Listing: Equatable {
        let generation: Int
        let tag: String?
        let query: String
    }
}

extension Gallery where Header == EmptyView {
    init(tag: String?, query: String = "") {
        self.init(tag: tag, query: query) { EmptyView() }
    }
}

// MARK: - Library

/// The Library tab: every image, newest first
struct LibraryPage: View {
    @Environment(Shelf.self) private var shelf

    var body: some View {
        Group {
            if !shelf.library.isEmpty {
                Gallery(tag: nil)
            } else if shelf.loading {
                ProgressView()
            } else {
                ContentUnavailableView {
                    Label("No Illustrations", systemImage: "photo.on.rectangle.angled")
                } description: {
                    Text("This folder has no images. Add some to it, or choose another folder.")
                } actions: {
                    Button("Choose Folder…") { shelf.choosingFolder = true }
                }
            }
        }
        .navigationTitle("Library")
        .toolbarTitleDisplayMode(.inlineLarge)
        .refreshable { await shelf.reload() }
        .addsImages()
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) { LibraryMenu() }
        }
    }
}

// MARK: - Search

/// The Search tab. Before anything is typed, a shelf of tags for each namespace, to browse; then
/// the tags and the images that match
struct SearchPage: View {
    @Environment(Shelf.self) private var shelf
    @State private var query = ""

    var body: some View {
        let text = query.trimmed
        Group {
            if text.isEmpty {
                shelves
            } else {
                let tags = searchTags(shelf.tags, text)
                Gallery(tag: nil, query: query, noResults: tags.isEmpty) {
                    if !tags.isEmpty {
                        TagShelf(tags: tags, fullNames: true)
                            .padding(.vertical)
                    }
                }
            }
        }
        .navigationTitle("Search")
        .toolbarTitleDisplayMode(.inlineLarge)
        .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always),
                    prompt: "Titles, Notes, and Tags")
        .textInputAutocapitalization(.never)
    }

    /// The tags, by namespace. A section's heading opens all the tags of its namespace
    private var shelves: some View {
        let shelves = sections(shelf.tags)
        return ScrollView {
            LazyVStack(alignment: .leading, spacing: 28) {
                ForEach(shelves) { section in
                    VStack(alignment: .leading, spacing: 10) {
                        NavigationLink(value: Route.namespace(section.namespace)) {
                            HStack(spacing: 4) {
                                Text(verbatim: heading(section.namespace))
                                    .font(.title2.bold())
                                Image(systemName: "chevron.forward")
                                    .font(.headline)
                                    .foregroundStyle(.secondary)
                            }
                        }
                        .buttonStyle(.plain)
                        .padding(.horizontal)
                        TagShelf(tags: section.tags)
                    }
                }
            }
            .padding(.vertical)
        }
        .overlay {
            if shelves.isEmpty {
                ContentUnavailableView("No Tags", systemImage: "tag",
                                       description: Text("Tags you add to illustrations appear here."))
            }
        }
    }
}

/// A section's heading: the namespace with its first letter in upper case
private func heading(_ namespace: String) -> String {
    namespace.isEmpty ? "Other Tags" : namespace.prefix(1).uppercased() + namespace.dropFirst()
}

/// All the tags of a namespace: what a search for `<namespace>:` finds. Those without a namespace
/// for ""
struct NamespacePage: View {
    let namespace: String
    @Environment(Shelf.self) private var shelf
    @AppStorage("tileSize") private var tileSize = TileSize.medium

    var body: some View {
        let tags = namespace.isEmpty
            ? shelf.tags.filter { $0.namespace.isEmpty }
            : searchTags(shelf.tags, namespace + ":")
        ScrollView {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: tileSize.card), spacing: 12, alignment: .top)], spacing: 20) {
                ForEach(tags) { TagCard(tag: $0) }
            }
            .padding()
        }
        .navigationTitle(heading(namespace))
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// A tag's gallery, with its own search
struct TagPage: View {
    let tag: String
    @State private var query = ""
    @Environment(Shelf.self) private var shelf
    @Environment(Router.self) private var router

    var body: some View {
        Gallery(tag: tag, query: query)
            .navigationTitle(tag)
            .navigationBarTitleDisplayMode(.inline)
            .searchable(text: $query, placement: .navigationBarDrawer)
            .toolbar {
                Menu("More", systemImage: "ellipsis") { TagActions(tag: tag) }
            }
            .onChange(of: shelf.retagged) { _, retagged in
                if let retagged, retagged.old == tag { follow(retagged.new) }
            }
    }

    /// Goes to the tag's new name, or back if it was removed
    private func follow(_ new: String?) {
        guard let i = router.path.lastIndex(of: .tag(tag)) else { return }
        if let new {
            router.path[i] = .tag(new)
        } else {
            router.path.removeSubrange(i...)
        }
    }
}

/// What can be done to a tag, in its card's context menu and its page's menu
struct TagActions: View {
    let tag: String
    @Environment(Shelf.self) private var shelf

    var body: some View {
        Button("Rename Tag…", systemImage: "pencil") { shelf.askRename(tag) }
        Button("Remove Tag…", systemImage: "tag.slash", role: .destructive) { shelf.removingTag = tag }
    }
}

/// Tags side by side, to scroll through
struct TagShelf: View {
    let tags: [Tag]
    var fullNames = false
    @AppStorage("tileSize") private var tileSize = TileSize.medium

    var body: some View {
        ScrollView(.horizontal) {
            LazyHStack(alignment: .top, spacing: 12) {
                ForEach(tags) { tag in
                    TagCard(tag: tag, fullName: fullNames)
                        .frame(width: tileSize.card)
                }
            }
            .padding(.horizontal)
        }
        .scrollIndicators(.hidden)
    }
}

/// A tag, as an album is shown in Photos: its cover, its name, and the number of its images
struct TagCard: View {
    let tag: Tag
    /// With the namespace, where tags of several are shown together
    var fullName = false

    var body: some View {
        NavigationLink(value: Route.tag(tag.name)) {
            VStack(alignment: .leading, spacing: 2) {
                Thumbnail(id: tag.cover)
                    .clipShape(.rect(cornerRadius: 10))
                    .padding(.bottom, 4)
                Text(verbatim: fullName ? tag.name : tag.short)
                    .font(.subheadline)
                    .lineLimit(1)
                Text(tag.count, format: .number)
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
        }
        .buttonStyle(.plain)
        .contextMenu { TagActions(tag: tag.name) }
    }
}
