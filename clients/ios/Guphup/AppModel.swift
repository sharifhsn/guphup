import Foundation
import Observation

@MainActor @Observable final class AppModel {
    var profile: DevProfile {
        didSet { UserDefaults.standard.set(profile.id.uuidString, forKey: "guphup.devProfile") }
    }
    var baseURLText: String {
        didSet { UserDefaults.standard.set(baseURLText, forKey: "guphup.apiBaseURL") }
    }
    var calls: [Call] = []
    var activeCall: Call?
    var isLoading = false
    var errorMessage: String?
    let room = AudioRoomModel()

    init() {
        let defaults = UserDefaults.standard
        let storedID = defaults.string(forKey: "guphup.devProfile").flatMap(UUID.init(uuidString:))
        profile = DevProfile.profiles.first(where: { $0.id == storedID }) ?? DevProfile.profiles[0]
        let bundledURL = Bundle.main.object(forInfoDictionaryKey: "GuphupAPIBaseURL") as? String
        let buildURL = bundledURL.flatMap { $0.isEmpty ? nil : $0 }
        baseURLText = defaults.string(forKey: "guphup.apiBaseURL")
            ?? buildURL
            ?? "http://127.0.0.1:8080"
    }

    var api: APIClient? { URL(string: baseURLText).map { APIClient(baseURL: $0, userID: profile.id) } }

    func loadCalls() async {
        guard let api else { errorMessage = "Enter a valid API URL."; return }
        isLoading = true; defer { isLoading = false }
        do { calls = try await api.calls(); errorMessage = nil } catch { errorMessage = error.localizedDescription }
    }

    func join(_ call: Call, accessCode: String? = nil, inviteToken: String? = nil) async throws {
        guard let api else { throw APIError.invalidResponse }
        let grant = try await api.join(call.id, accessCode: accessCode, inviteToken: inviteToken)
        try await connect(call, grant: grant)
    }

    func connect(_ call: Call, grant: JoinResponse) async throws {
        guard let api else { throw APIError.invalidResponse }
        await room.connect(grant)
        guard room.state == .connected else {
            throw APIError.server(503, room.errorMessage ?? "Could not connect to the audio room.")
        }
        do {
            for attempt in 0..<3 {
                do {
                    try await api.confirmPresence(call.id)
                    break
                } catch {
                    if attempt == 2 { throw error }
                    try await Task.sleep(for: .milliseconds(250))
                }
            }
        } catch {
            await room.disconnect()
            throw error
        }
        activeCall = call
    }
}
