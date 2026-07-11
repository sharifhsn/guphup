import SwiftUI

@main struct GuphupApp: App {
    @State private var model = AppModel()
    var body: some Scene { WindowGroup { RootView().environment(model) } }
}
