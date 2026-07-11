import AVFoundation
import Foundation
import LiveKit
import Observation

@MainActor @Observable final class AudioRoomModel {
    enum State: String { case disconnected, connecting, connected, reconnecting }
    private(set) var state: State = .disconnected
    private(set) var role: ParticipantRole = .listener
    private(set) var participantCount = 0
    private(set) var microphoneEnabled = false
    private(set) var audioNotice: String?
    var errorMessage: String?
    private var room: Room?
    private var roomDelegate: RoomEvents?
    private var notificationTokens: [NSObjectProtocol] = []

    init() { observeAudioSession() }
    isolated deinit {
        for token in notificationTokens { NotificationCenter.default.removeObserver(token) }
    }

    func connect(_ grant: JoinResponse) async {
        await disconnect()
        state = .connecting; role = grant.participantRole; errorMessage = nil
        let events = RoomEvents { [weak self] state in
            Task { @MainActor in self?.state = state }
        } participantsChanged: { [weak self] room in
            Task { @MainActor in self?.participantCount = room.remoteParticipants.count + 1 }
        } disconnected: { [weak self] error in
            Task { @MainActor in
                let message = error?.localizedDescription
                self?.errorMessage = message?.localizedCaseInsensitiveContains("participant removed") == true ? nil : message
                self?.microphoneEnabled = false
                self?.participantCount = 0
                self?.state = .disconnected
            }
        }
        let room = Room(delegate: events)
        roomDelegate = events
        self.room = room
        do {
            try await room.connect(url: grant.livekitURL.absoluteString, token: grant.token)
            participantCount = room.remoteParticipants.count + 1
            state = .connected
        } catch {
            errorMessage = error.localizedDescription; state = .disconnected; self.room = nil; roomDelegate = nil
        }
    }

    func setMicrophone(enabled: Bool) async {
        guard role.canPublishMicrophone else { errorMessage = "Your server-assigned listener role cannot publish audio."; return }
        if enabled {
            let allowed = await AVAudioApplication.requestRecordPermission()
            guard allowed else { errorMessage = "Microphone access is required to speak."; return }
        }
        do { try await room?.localParticipant.setMicrophone(enabled: enabled); microphoneEnabled = enabled }
        catch { errorMessage = error.localizedDescription }
    }

    func disconnect() async {
        if microphoneEnabled { _ = try? await room?.localParticipant.setMicrophone(enabled: false) }
        await room?.disconnect()
        room = nil; roomDelegate = nil; microphoneEnabled = false; participantCount = 0; errorMessage = nil; state = .disconnected
    }

    private func observeAudioSession() {
        let center = NotificationCenter.default
        notificationTokens.append(center.addObserver(forName: AVAudioSession.interruptionNotification, object: nil, queue: .main) { [weak self] note in
            let typeValue = note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt
            Task { @MainActor in
                guard let self, let typeValue, let type = AVAudioSession.InterruptionType(rawValue: typeValue) else { return }
                self.audioNotice = type == .began ? "Audio interrupted" : "Audio restored"
            }
        })
        notificationTokens.append(center.addObserver(forName: AVAudioSession.routeChangeNotification, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in self?.audioNotice = "Audio route changed" }
        })
    }
}

private final class RoomEvents: NSObject, RoomDelegate, @unchecked Sendable {
    let stateChanged: @Sendable (AudioRoomModel.State) -> Void
    let participantsChanged: @Sendable (Room) -> Void
    let disconnected: @Sendable (Error?) -> Void

    init(stateChanged: @escaping @Sendable (AudioRoomModel.State) -> Void,
         participantsChanged: @escaping @Sendable (Room) -> Void,
         disconnected: @escaping @Sendable (Error?) -> Void) {
        self.stateChanged = stateChanged
        self.participantsChanged = participantsChanged
        self.disconnected = disconnected
    }

    func roomIsReconnecting(_ room: Room) { stateChanged(.reconnecting) }
    func roomDidReconnect(_ room: Room) { stateChanged(.connected) }
    func room(_ room: Room, didStartReconnectWithMode reconnectMode: ReconnectMode) { stateChanged(.reconnecting) }
    func room(_ room: Room, didCompleteReconnectWithMode reconnectMode: ReconnectMode) { stateChanged(.connected) }
    func room(_ room: Room, participantDidConnect participant: RemoteParticipant) { participantsChanged(room) }
    func room(_ room: Room, participantDidDisconnect participant: RemoteParticipant) { participantsChanged(room) }
    func room(_ room: Room, didDisconnectWithError error: LiveKitError?) { disconnected(error) }
}
