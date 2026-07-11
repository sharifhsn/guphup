import Foundation

struct DevProfile: Identifiable, Hashable, Sendable {
    let id: UUID
    let name: String
    static let profiles = [
        DevProfile(id: UUID(uuidString: "11111111-1111-4111-8111-111111111111")!, name: "Host Alice"),
        DevProfile(id: UUID(uuidString: "22222222-2222-4222-8222-222222222222")!, name: "Listener Bob")
    ]
}

enum CallVisibility: String, Codable, Hashable, Sendable {
    case `public`, `private`
}

enum CallState: String, Codable, Hashable, Sendable {
    case scheduled, live, ending, ended
}

struct Call: Codable, Identifiable, Hashable, Sendable {
    let id: UUID
    let hostID: UUID
    var title: String
    var description: String?
    var visibility: CallVisibility
    var state: CallState
    var scheduledAt: Date?
    var startedAt: Date?
    var endedAt: Date?
    var participantCount: Int
    var ranking: QualityScore

    var hostDisplayName: String {
        DevProfile.profiles.first(where: { $0.id == hostID })?.name
            ?? "Host \(hostID.uuidString.prefix(8))"
    }

    enum CodingKeys: String, CodingKey {
        case id, title, description, visibility, state, ranking
        case hostID = "host_id"
        case scheduledAt = "scheduled_at"
        case startedAt = "started_at"
        case endedAt = "ended_at"
        case participantCount = "participant_count"
    }
}

struct QualityScore: Codable, Hashable, Sendable {
    let version: String
    let total: Double
    let bayesianRating: Double
    let retention: Double
    let repeatListeners: Double
    let followsEarned: Double
    let scheduleReliability: Double
    let verified: Double
    let moderationPenalty: Double
    let fraudPenalty: Double

    enum CodingKeys: String, CodingKey {
        case version, total, retention, verified
        case bayesianRating = "bayesian_rating"
        case repeatListeners = "repeat_listeners"
        case followsEarned = "follows_earned"
        case scheduleReliability = "schedule_reliability"
        case moderationPenalty = "moderation_penalty"
        case fraudPenalty = "fraud_penalty"
    }
}

struct CreateCallRequest: Codable, Sendable {
    let title: String
    let description: String?
    let visibility: CallVisibility
    let accessCode: String?
    let scheduledAt: Date?
    enum CodingKeys: String, CodingKey {
        case title, description, visibility
        case accessCode = "access_code"
        case scheduledAt = "scheduled_at"
    }
}

struct JoinCallRequest: Codable, Sendable {
    let accessCode: String?
    let inviteToken: String?
    enum CodingKeys: String, CodingKey {
        case accessCode = "access_code"
        case inviteToken = "invite_token"
    }
}

struct JoinResponse: Codable, Sendable {
    let livekitURL: URL
    let token: String
    let roomName: String
    let participantRole: ParticipantRole
    let expiresAt: Date
    enum CodingKeys: String, CodingKey {
        case livekitURL = "livekit_url"
        case token
        case roomName = "room_name"
        case participantRole = "participant_role"
        case expiresAt = "expires_at"
    }
}

enum ParticipantRole: String, Codable, CaseIterable, Identifiable, Sendable {
    case host, cohost, speaker, listener
    var id: Self { self }
    var canPublishMicrophone: Bool { self != .listener }
}

struct CreateInviteRequest: Codable, Sendable { let role: ParticipantRole }
struct InviteResponse: Codable, Sendable {
    let inviteToken: String
    let expiresAt: Date
    enum CodingKeys: String, CodingKey {
        case inviteToken = "invite_token"
        case expiresAt = "expires_at"
    }
}
struct RatingRequest: Codable, Sendable { let rating: Int }
struct ReportRequest: Codable, Sendable { let reason: String; let details: String? }
