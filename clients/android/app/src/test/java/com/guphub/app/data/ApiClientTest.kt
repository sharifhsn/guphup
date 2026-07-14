package com.guphub.app.data

import kotlinx.coroutines.test.runTest
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test

class ApiClientTest {
    private val server = MockWebServer()
    private val userId = "11111111-1111-4111-8111-111111111111"

    @Before fun setUp() = server.start()

    @After fun tearDown() = server.close()

    @Test fun `create uses expected method path header and snake case body`() = runTest {
        server.enqueue(MockResponse.Builder().body(callJson).build())
        val api = GuphubApiClient(server.url("/").toString(), userId)

        api.create(CreateCallRequest("Hello", visibility = CallVisibility.PRIVATE, accessCode = "secret"))

        val request = server.takeRequest()
        assertEquals("POST", request.method)
        assertEquals("/v1/calls", request.url.encodedPath)
        assertEquals(userId, request.headers["X-Guphub-Dev-User"])
        assertEquals(
            "{\"title\":\"Hello\",\"visibility\":\"private\",\"access_code\":\"secret\"}",
            requireNotNull(request.body).utf8(),
        )
    }

    @Test fun `follow false uses delete endpoint`() = runTest {
        server.enqueue(MockResponse.Builder().code(204).build())
        val api = GuphubApiClient(server.url("/").toString(), userId)

        api.follow("host-id", false)

        val request = server.takeRequest()
        assertEquals("DELETE", request.method)
        assertEquals("/v1/hosts/host-id/follow", request.url.encodedPath)
    }

    @Test fun `start posts an empty request body`() = runTest {
        server.enqueue(MockResponse.Builder().code(204).build())
        val api = GuphubApiClient(server.url("/").toString(), userId)

        api.start("call-id")

        val request = server.takeRequest()
        assertEquals("POST", request.method)
        assertEquals("/v1/calls/call-id/start", request.url.encodedPath)
        assertEquals(0L, request.bodySize)
    }

    @Test fun `decodes snake case call response`() = runTest {
        server.enqueue(MockResponse.Builder().body(callJson).build())
        val call = GuphubApiClient(server.url("/").toString(), userId).call("call-id")
        assertEquals("host-id", call.hostId)
        assertEquals(3L, call.participantCount)
        assertEquals(CallState.LIVE, call.state)
    }

    @Test fun `private access joins before loading protected call details`() = runTest {
        server.enqueue(MockResponse.Builder().body(joinJson).build())
        server.enqueue(MockResponse.Builder().body(callJson).build())
        val api = GuphubApiClient(server.url("/").toString(), userId)

        val joined = api.joinAndLoadCall("call-id", accessCode = "secret")

        assertEquals(ParticipantRole.LISTENER, joined.grant.participantRole)
        assertEquals("call-id", joined.call.id)
        val joinRequest = server.takeRequest()
        assertEquals("POST", joinRequest.method)
        assertEquals("/v1/calls/call-id/join", joinRequest.url.encodedPath)
        val detailRequest = server.takeRequest()
        assertEquals("GET", detailRequest.method)
        assertEquals("/v1/calls/call-id", detailRequest.url.encodedPath)
    }

    private companion object {
        val callJson = """{"id":"call-id","host_id":"host-id","title":"Hello","description":null,"visibility":"public","state":"live","participant_count":3,"ranking":{"version":"v1","total":1.0,"bayesian_rating":1.0,"retention":1.0,"repeat_listeners":1.0,"follows_earned":1.0,"schedule_reliability":1.0,"verified":1.0,"moderation_penalty":0.0,"fraud_penalty":0.0}}"""
        val joinJson = """{"livekit_url":"ws://127.0.0.1:7880","token":"grant","room_name":"call-room","participant_role":"listener","expires_at":"2026-07-11T12:00:00Z"}"""
    }
}
