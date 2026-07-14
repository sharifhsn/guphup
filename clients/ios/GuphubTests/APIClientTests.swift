import XCTest
@testable import Guphub

final class APIClientTests: XCTestCase {
    func testJoinResponseDecoding() throws {
        let json = #"{"livekit_url":"wss://lk.example.test","token":"secret","room_name":"call-1","participant_role":"listener","expires_at":"2026-07-11T18:00:00Z"}"#.data(using: .utf8)!
        let decoder = JSONDecoder(); decoder.dateDecodingStrategy = .iso8601
        let value = try decoder.decode(JoinResponse.self, from: json)
        XCTAssertEqual(value.participantRole, .listener); XCTAssertEqual(value.roomName, "call-1")
    }

    func testJoinRequestConstructionAndDevIdentity() throws {
        let user = DevProfile.profiles[0].id
        let client = APIClient(baseURL: URL(string: "http://127.0.0.1:8080")!, userID: user)
        let request = try client.makeRequest("v1/calls/abc/join", method: "POST", body: JoinCallRequest(accessCode: "2468", inviteToken: nil))
        XCTAssertEqual(request.url?.absoluteString, "http://127.0.0.1:8080/v1/calls/abc/join")
        XCTAssertEqual(request.value(forHTTPHeaderField: "X-Guphub-Dev-User"), user.uuidString.lowercased())
        XCTAssertEqual(try JSONSerialization.jsonObject(with: request.httpBody!) as? [String: String], ["access_code": "2468"])
    }

    func testCanonicalCallResponseDecoding() throws {
        let json = #"{"id":"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa","host_id":"11111111-1111-4111-8111-111111111111","title":"A real call","description":null,"visibility":"public","state":"live","scheduled_at":null,"started_at":"2026-07-11T18:00:00.183523Z","ended_at":null,"participant_count":2,"ranking":{"version":"host-quality-v1","total":0.72,"bayesian_rating":0.8,"retention":0.7,"repeat_listeners":0.6,"follows_earned":0.5,"schedule_reliability":1.0,"verified":0.05,"moderation_penalty":0.0,"fraud_penalty":0.0}}"#.data(using: .utf8)!
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        let value = try decoder.decode(Call.self, from: json)
        XCTAssertEqual(value.state, .live)
        XCTAssertEqual(value.participantCount, 2)
        XCTAssertEqual(value.ranking.version, "host-quality-v1")
    }

    func testBlockRequestConstruction() throws {
        let user = DevProfile.profiles[1].id
        let target = DevProfile.profiles[0].id
        let client = APIClient(baseURL: URL(string: "http://127.0.0.1:8080")!, userID: user)
        let request = try client.makeRequest("v1/users/\(target)/block", method: "PUT")
        XCTAssertEqual(request.url?.absoluteString, "http://127.0.0.1:8080/v1/users/\(target)/block")
        XCTAssertEqual(request.httpMethod, "PUT")
        XCTAssertEqual(request.value(forHTTPHeaderField: "X-Guphub-Dev-User"), user.uuidString.lowercased())
    }

    func testMicRoleGating() {
        XCTAssertFalse(ParticipantRole.listener.canPublishMicrophone)
        XCTAssertTrue(ParticipantRole.host.canPublishMicrophone)
        XCTAssertTrue(ParticipantRole.cohost.canPublishMicrophone)
        XCTAssertTrue(ParticipantRole.speaker.canPublishMicrophone)
    }
}
