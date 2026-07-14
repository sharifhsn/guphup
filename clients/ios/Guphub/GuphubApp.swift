import SwiftUI

@main struct GuphubApp: App {
    @State private var model = AppModel()
    var body: some Scene { WindowGroup { RootView().environment(model) } }
}
