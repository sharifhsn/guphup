package com.guphub.app.audio

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import androidx.core.content.ContextCompat
import com.guphub.app.data.JoinResponse
import com.guphub.app.data.ParticipantRole
import io.livekit.android.LiveKit
import io.livekit.android.events.RoomEvent
import io.livekit.android.room.Room
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.flow.transform
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

enum class AudioRoomConnectionState {
    DISCONNECTED,
    CONNECTING,
    CONNECTED,
    RECONNECTING,
    ENDED,
}

data class AudioRoomState(
    val connection: AudioRoomConnectionState = AudioRoomConnectionState.DISCONNECTED,
    val participantCount: Int = 0,
    val microphoneEnabled: Boolean = false,
    val participantRole: ParticipantRole? = null,
    val error: String? = null,
)

interface AudioRoomManager {
    val state: StateFlow<AudioRoomState>

    suspend fun connect(joinResponse: JoinResponse)

    suspend fun disconnect()

    suspend fun setMicrophoneEnabled(enabled: Boolean)

    fun release()
}

class DefaultAudioRoomManager(
    private val roomFactory: AudioRoomFactory,
) : AudioRoomManager {
    constructor(context: Context) : this(LiveKitAudioRoomFactory(context.applicationContext))

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val operationMutex = Mutex()
    private val mutableState = MutableStateFlow(AudioRoomState())
    override val state: StateFlow<AudioRoomState> = mutableState.asStateFlow()

    private var room: AudioRoom? = null
    private var eventJob: Job? = null
    private var released = false

    override suspend fun connect(joinResponse: JoinResponse) {
        operationMutex.withLock {
            check(!released) { "AudioRoomManager has been released." }
            closeCurrentRoom()

            val newRoom = roomFactory.create()
            room = newRoom
            mutableState.value = AudioRoomState(
                connection = AudioRoomConnectionState.CONNECTING,
                participantRole = joinResponse.participantRole,
            )
            eventJob = scope.launch {
                newRoom.events.collect { event -> handleEvent(newRoom, event) }
            }

            try {
                newRoom.connect(joinResponse.livekitUrl, joinResponse.token)
                if (room === newRoom) {
                    mutableState.value = mutableState.value.copy(
                        connection = AudioRoomConnectionState.CONNECTED,
                        participantCount = newRoom.participantCount,
                    )
                }
            } catch (error: Exception) {
                if (room === newRoom) {
                    eventJob?.cancel()
                    eventJob = null
                    room = null
                    newRoom.release()
                    mutableState.value = mutableState.value.copy(
                        connection = AudioRoomConnectionState.DISCONNECTED,
                        participantCount = 0,
                        microphoneEnabled = false,
                        error = error.message ?: "Unable to connect to the audio room.",
                    )
                }
            }
        }
    }

    override suspend fun disconnect() {
        operationMutex.withLock {
            closeCurrentRoom()
            mutableState.value = AudioRoomState()
        }
    }

    override suspend fun setMicrophoneEnabled(enabled: Boolean) {
        operationMutex.withLock {
            val current = mutableState.value
            val activeRoom = room
            if (current.participantRole == ParticipantRole.LISTENER) {
                mutableState.value = current.copy(
                    microphoneEnabled = false,
                    error = "Your server-assigned listener role cannot publish audio.",
                )
                return
            }
            if (current.participantRole == null || activeRoom == null ||
                current.connection != AudioRoomConnectionState.CONNECTED
            ) {
                mutableState.value = current.copy(error = "Connect to the audio room before using the microphone.")
                return
            }
            if (enabled && !activeRoom.hasRecordAudioPermission()) {
                mutableState.value = current.copy(
                    microphoneEnabled = false,
                    error = "Microphone permission is required to speak.",
                )
                return
            }

            try {
                val changed = activeRoom.setMicrophoneEnabled(enabled)
                mutableState.value = mutableState.value.copy(
                    microphoneEnabled = enabled && changed,
                    error = if (changed) null else "LiveKit could not change the microphone state.",
                )
            } catch (error: Exception) {
                mutableState.value = mutableState.value.copy(
                    microphoneEnabled = false,
                    error = error.message ?: "Unable to change the microphone state.",
                )
            }
        }
    }

    override fun release() {
        if (released) return
        released = true
        closeCurrentRoom()
        mutableState.value = AudioRoomState()
        scope.cancel()
    }

    private fun handleEvent(source: AudioRoom, event: AudioRoomEvent) {
        if (room !== source) return
        when (event) {
            AudioRoomEvent.Connected -> mutableState.value = mutableState.value.copy(
                connection = AudioRoomConnectionState.CONNECTED,
                participantCount = source.participantCount,
                error = null,
            )
            AudioRoomEvent.Reconnecting -> mutableState.value = mutableState.value.copy(
                connection = AudioRoomConnectionState.RECONNECTING,
            )
            AudioRoomEvent.Reconnected -> mutableState.value = mutableState.value.copy(
                connection = AudioRoomConnectionState.CONNECTED,
                participantCount = source.participantCount,
            )
            AudioRoomEvent.ParticipantsChanged -> mutableState.value = mutableState.value.copy(
                participantCount = source.participantCount,
            )
            is AudioRoomEvent.Ended -> {
                room = null
                mutableState.value = mutableState.value.copy(
                    connection = AudioRoomConnectionState.ENDED,
                    participantCount = 0,
                    microphoneEnabled = false,
                    error = event.error,
                )
                source.release()
            }
        }
    }

    private fun closeCurrentRoom() {
        eventJob?.cancel()
        eventJob = null
        room?.release()
        room = null
    }
}

fun interface AudioRoomFactory {
    fun create(): AudioRoom
}

interface AudioRoom {
    val events: Flow<AudioRoomEvent>
    val participantCount: Int

    suspend fun connect(url: String, token: String)

    suspend fun setMicrophoneEnabled(enabled: Boolean): Boolean

    fun hasRecordAudioPermission(): Boolean

    fun release()
}

sealed interface AudioRoomEvent {
    data object Connected : AudioRoomEvent
    data object Reconnecting : AudioRoomEvent
    data object Reconnected : AudioRoomEvent
    data object ParticipantsChanged : AudioRoomEvent
    data class Ended(val error: String?) : AudioRoomEvent
}

private class LiveKitAudioRoomFactory(private val context: Context) : AudioRoomFactory {
    override fun create(): AudioRoom = LiveKitAudioRoom(context, LiveKit.create(context))
}

private class LiveKitAudioRoom(
    private val context: Context,
    private val room: Room,
) : AudioRoom {
    override val events: Flow<AudioRoomEvent> = room.events.events.transform { event ->
        when (event) {
            is RoomEvent.Connected -> emit(AudioRoomEvent.Connected)
            is RoomEvent.Reconnecting -> emit(AudioRoomEvent.Reconnecting)
            is RoomEvent.Reconnected -> emit(AudioRoomEvent.Reconnected)
            is RoomEvent.ParticipantConnected,
            is RoomEvent.ParticipantDisconnected,
            -> emit(AudioRoomEvent.ParticipantsChanged)
            is RoomEvent.Disconnected -> emit(
                AudioRoomEvent.Ended(event.error?.message),
            )
            else -> Unit
        }
    }

    override val participantCount: Int
        get() = room.remoteParticipants.size + 1

    override suspend fun connect(url: String, token: String) {
        room.connect(url, token)
    }

    override suspend fun setMicrophoneEnabled(enabled: Boolean): Boolean =
        room.localParticipant.setMicrophoneEnabled(enabled)

    override fun hasRecordAudioPermission(): Boolean =
        ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) ==
            PackageManager.PERMISSION_GRANTED

    override fun release() {
        room.release()
    }
}
