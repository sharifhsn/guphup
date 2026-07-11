package com.guphup.app.audio

import com.guphup.app.data.JoinResponse
import com.guphup.app.data.ParticipantRole
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

class AudioRoomManagerTest {
    private val dispatcher = StandardTestDispatcher()

    @Before
    fun setUp() {
        Dispatchers.setMain(dispatcher)
    }

    @After
    fun tearDown() {
        Dispatchers.resetMain()
    }

    @Test
    fun `listener role never publishes audio`() = runTest(dispatcher) {
        val room = FakeAudioRoom()
        val manager = DefaultAudioRoomManager(AudioRoomFactory { room })

        manager.connect(join(ParticipantRole.LISTENER))
        manager.setMicrophoneEnabled(true)

        assertEquals(0, room.microphoneChanges)
        assertFalse(manager.state.value.microphoneEnabled)
        assertTrue(manager.state.value.error.orEmpty().contains("listener role"))
        manager.release()
    }

    @Test
    fun `publisher needs permission before enabling microphone`() = runTest(dispatcher) {
        val room = FakeAudioRoom(hasPermission = false)
        val manager = DefaultAudioRoomManager(AudioRoomFactory { room })

        manager.connect(join(ParticipantRole.HOST))
        manager.setMicrophoneEnabled(true)
        assertEquals(0, room.microphoneChanges)
        assertFalse(manager.state.value.microphoneEnabled)

        room.hasPermission = true
        manager.setMicrophoneEnabled(true)
        assertEquals(1, room.microphoneChanges)
        assertTrue(manager.state.value.microphoneEnabled)
        manager.release()
    }

    @Test
    fun `disconnect releases room and clears state`() = runTest(dispatcher) {
        val room = FakeAudioRoom()
        val manager = DefaultAudioRoomManager(AudioRoomFactory { room })

        manager.connect(join(ParticipantRole.HOST))
        manager.disconnect()

        assertTrue(room.released)
        assertEquals(AudioRoomConnectionState.DISCONNECTED, manager.state.value.connection)
        assertEquals(null, manager.state.value.participantRole)
        manager.release()
    }

    private fun join(role: ParticipantRole) = JoinResponse(
        livekitUrl = "ws://127.0.0.1:7880",
        token = "server-grant",
        roomName = "call-room",
        participantRole = role,
        expiresAt = "2026-07-11T12:00:00Z",
    )
}

private class FakeAudioRoom(
    var hasPermission: Boolean = true,
) : AudioRoom {
    override val events: Flow<AudioRoomEvent> = MutableSharedFlow(extraBufferCapacity = 4)
    override val participantCount: Int = 1
    var microphoneChanges = 0
    var released = false

    override suspend fun connect(url: String, token: String) = Unit

    override suspend fun setMicrophoneEnabled(enabled: Boolean): Boolean {
        microphoneChanges += 1
        return true
    }

    override fun hasRecordAudioPermission(): Boolean = hasPermission

    override fun release() {
        released = true
    }
}
