import Foundation

enum APIError: LocalizedError {
    case invalidResponse, server(Int, String)
    var errorDescription: String? {
        switch self { case .invalidResponse: "The server returned an invalid response."; case let .server(code, message): "Server error \(code): \(message)" }
    }
}

struct APIClient: Sendable {
    var baseURL: URL
    var userID: UUID
    var session: URLSession = .shared

    private static var encoder: JSONEncoder { let e = JSONEncoder(); e.dateEncodingStrategy = .iso8601; return e }
    private static var decoder: JSONDecoder { let d = JSONDecoder(); d.dateDecodingStrategy = .iso8601; return d }

    func request<T: Decodable>(_ path: String, method: String = "GET", body: (any Encodable)? = nil) async throws -> T {
        let request = try makeRequest(path, method: method, body: body)
        let (data, response) = try await session.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw APIError.invalidResponse }
        guard (200..<300).contains(http.statusCode) else { throw APIError.server(http.statusCode, String(data: data, encoding: .utf8) ?? "Unknown error") }
        return try Self.decoder.decode(T.self, from: data)
    }

    func requestVoid(_ path: String, method: String = "POST", body: (any Encodable)? = nil) async throws {
        let request = try makeRequest(path, method: method, body: body)
        let (data, response) = try await session.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw APIError.invalidResponse }
        guard (200..<300).contains(http.statusCode) else { throw APIError.server(http.statusCode, String(data: data, encoding: .utf8) ?? "Unknown error") }
    }

    func makeRequest(_ path: String, method: String = "GET", body: (any Encodable)? = nil) throws -> URLRequest {
        var request = URLRequest(url: baseURL.appending(path: path))
        request.httpMethod = method
        request.setValue(userID.uuidString.lowercased(), forHTTPHeaderField: "X-Guphup-Dev-User")
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if let body { request.httpBody = try Self.encoder.encode(AnyEncodable(body)); request.setValue("application/json", forHTTPHeaderField: "Content-Type") }
        return request
    }

    func calls() async throws -> [Call] { try await request("v1/calls") }
    func call(_ id: UUID) async throws -> Call { try await request("v1/calls/\(id)") }
    func create(_ value: CreateCallRequest) async throws -> Call { try await request("v1/calls", method: "POST", body: value) }
    func start(_ id: UUID) async throws { try await requestVoid("v1/calls/\(id)/start") }
    func createInvite(_ id: UUID, role: ParticipantRole) async throws -> InviteResponse { try await request("v1/calls/\(id)/invites", method: "POST", body: CreateInviteRequest(role: role)) }
    func join(_ id: UUID, accessCode: String? = nil, inviteToken: String? = nil) async throws -> JoinResponse { try await request("v1/calls/\(id)/join", method: "POST", body: JoinCallRequest(accessCode: accessCode, inviteToken: inviteToken)) }
    func confirmPresence(_ id: UUID) async throws { try await requestVoid("v1/calls/\(id)/presence") }
    func leave(_ id: UUID) async throws { try await requestVoid("v1/calls/\(id)/leave") }
    func end(_ id: UUID) async throws { try await requestVoid("v1/calls/\(id)/end") }
    func rate(_ id: UUID, rating: Int) async throws { try await requestVoid("v1/calls/\(id)/ratings", body: RatingRequest(rating: rating)) }
    func follow(hostID: UUID, followed: Bool) async throws { try await requestVoid("v1/hosts/\(hostID)/follow", method: followed ? "PUT" : "DELETE") }
    func block(userID: UUID, blocked: Bool) async throws { try await requestVoid("v1/users/\(userID)/block", method: blocked ? "PUT" : "DELETE") }
    func report(_ id: UUID, reason: String, details: String?) async throws { try await requestVoid("v1/calls/\(id)/reports", body: ReportRequest(reason: reason, details: details)) }
}

private struct AnyEncodable: Encodable {
    let encodeValue: (Encoder) throws -> Void
    init(_ value: any Encodable) { encodeValue = value.encode }
    func encode(to encoder: Encoder) throws { try encodeValue(encoder) }
}
