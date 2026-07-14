package com.guphub.app.data

import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Test

class ModelsTest {
    private val json = Json { explicitNulls = false }

    @Test fun `join request serializes wire names and omits nulls`() {
        assertEquals(
            "{\"invite_token\":\"invite-1\"}",
            json.encodeToString(JoinCallRequest(inviteToken = "invite-1")),
        )
    }

    @Test fun `participant role serializes contract value`() {
        assertEquals("\"cohost\"", json.encodeToString(ParticipantRole.COHOST))
    }
}
