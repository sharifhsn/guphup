package com.guphup.app

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import com.guphup.app.audio.AudioRoomConnectionState
import com.guphup.app.audio.AudioRoomManager
import com.guphup.app.audio.DefaultAudioRoomManager
import com.guphup.app.data.ApiException
import com.guphup.app.data.Call
import com.guphup.app.data.CallVisibility
import com.guphup.app.data.CreateCallRequest
import com.guphup.app.data.DevProfile
import com.guphup.app.data.GuphupApiClient
import com.guphup.app.data.InviteResponse
import com.guphup.app.data.JoinResponse
import com.guphup.app.data.ParticipantRole
import com.guphup.app.data.SettingsStore
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

sealed interface AppDestination {
    data object Home : AppDestination
    data object Detail : AppDestination
    data object Create : AppDestination
    data object PrivateAccess : AppDestination
    data object Settings : AppDestination
    data object LiveRoom : AppDestination
}

data class AppUiState(
    val destination: AppDestination = AppDestination.Home,
    val profile: DevProfile = DevProfile.default,
    val baseUrl: String = BuildConfig.GUPHUP_API_BASE_URL,
    val calls: List<Call> = emptyList(),
    val selectedCall: Call? = null,
    val activeCall: Call? = null,
    val invite: InviteResponse? = null,
    val followed: Boolean = false,
    val loading: Boolean = true,
    val error: String? = null,
)

class GuphupViewModel(
    application: Application,
    val audioRoom: AudioRoomManager = DefaultAudioRoomManager(application),
    private val settingsStore: SettingsStore = SettingsStore(application),
) : AndroidViewModel(application) {
    private val mutableUi = MutableStateFlow(AppUiState())
    val ui: StateFlow<AppUiState> = mutableUi.asStateFlow()

    init {
        viewModelScope.launch {
            combine(settingsStore.selectedProfileId, settingsStore.baseUrl) { profileId, baseUrl ->
                profileId to baseUrl
            }
                .distinctUntilChanged()
                .collectLatest { (profileId, baseUrl) ->
                    val profile = DevProfile.profiles.firstOrNull { it.id == profileId }
                        ?: DevProfile.default
                    mutableUi.update { it.copy(profile = profile, baseUrl = baseUrl) }
                    try {
                        refreshCallsInternal()
                    } catch (error: Throwable) {
                        mutableUi.update {
                            it.copy(
                                loading = false,
                                error = error.message ?: "The API could not be reached.",
                            )
                        }
                    }
                }
        }
    }

    fun refreshCalls() = launchOperation { refreshCallsInternal() }

    fun selectProfile(profile: DevProfile) = launchOperation {
        settingsStore.selectProfile(profile.id)
    }

    fun saveBaseUrl(value: String) = launchOperation {
        settingsStore.setBaseUrl(value)
    }

    fun showCreate() = mutableUi.update { it.copy(destination = AppDestination.Create) }
    fun showPrivateAccess() = mutableUi.update { it.copy(destination = AppDestination.PrivateAccess) }
    fun showSettings() = mutableUi.update { it.copy(destination = AppDestination.Settings) }

    fun showCall(call: Call) {
        mutableUi.update {
            it.copy(destination = AppDestination.Detail, selectedCall = call, invite = null)
        }
        launchOperation {
            val refreshed = client().call(call.id)
            mutableUi.update { it.copy(selectedCall = refreshed) }
        }
    }

    fun goHome() {
        mutableUi.update {
            it.copy(
                destination = AppDestination.Home,
                selectedCall = null,
                invite = null,
                followed = false,
            )
        }
        refreshCalls()
    }

    fun createCall(
        title: String,
        description: String?,
        visibility: CallVisibility,
        accessCode: String?,
        scheduledAt: String?,
    ) = launchOperation {
        require(title.isNotBlank()) { "Enter a title." }
        if (visibility == CallVisibility.PRIVATE) {
            require((accessCode?.length ?: 0) >= 6) {
                "Private access codes must contain at least six characters."
            }
        }
        val call = client().create(
            CreateCallRequest(
                title = title.trim(),
                description = description?.trim()?.ifBlank { null },
                visibility = visibility,
                accessCode = accessCode?.ifBlank { null },
                scheduledAt = scheduledAt,
            ),
        )
        mutableUi.update {
            it.copy(destination = AppDestination.Detail, selectedCall = call, invite = null)
        }
        refreshCallsInternal(keepDestination = true)
    }

    fun startAndJoin() = launchOperation {
        val call = requireSelectedCall()
        client().start(call.id)
        val started = client().call(call.id)
        mutableUi.update { it.copy(selectedCall = started) }
        connectToCall(started, null, null)
    }

    fun joinSelected(accessCode: String? = null, inviteToken: String? = null) = launchOperation {
        connectToCall(requireSelectedCall(), accessCode, inviteToken)
    }

    fun joinPrivate(callId: String, accessCode: String?, inviteToken: String?) = launchOperation {
        require(callId.isNotBlank()) { "Enter the call ID." }
        val api = client()
        val joined = api.joinAndLoadCall(
            id = callId.trim(),
            accessCode = accessCode?.ifBlank { null },
            inviteToken = inviteToken?.ifBlank { null },
        )
        mutableUi.update { it.copy(selectedCall = joined.call) }
        connectToCall(api, joined.call, joined.grant)
    }

    fun leaveActiveCall() = launchOperation {
        val call = mutableUi.value.activeCall ?: return@launchOperation
        try {
            client().leave(call.id)
        } catch (error: ApiException) {
            if (error.statusCode != 404) throw error
        }
        audioRoom.disconnect()
        mutableUi.update {
            it.copy(destination = AppDestination.Home, activeCall = null, selectedCall = null)
        }
        refreshCallsInternal()
    }

    fun endActiveCall() = launchOperation {
        val call = mutableUi.value.activeCall ?: requireSelectedCall()
        client().end(call.id)
        audioRoom.disconnect()
        mutableUi.update {
            it.copy(destination = AppDestination.Home, activeCall = null, selectedCall = null)
        }
        refreshCallsInternal()
    }

    fun setMicrophoneEnabled(enabled: Boolean) = launchOperation {
        audioRoom.setMicrophoneEnabled(enabled)
    }

    fun microphonePermissionDenied() {
        mutableUi.update { it.copy(error = "Microphone permission is required to speak.") }
    }

    fun createInvite(role: ParticipantRole) = launchOperation {
        require(role != ParticipantRole.HOST) { "Host invites are not allowed." }
        val invite = client().createInvite(requireSelectedCall().id, role)
        mutableUi.update { it.copy(invite = invite) }
    }

    fun toggleFollow() = launchOperation {
        val call = requireSelectedCall()
        val next = !mutableUi.value.followed
        client().follow(call.hostId, next)
        mutableUi.update { it.copy(followed = next) }
    }

    fun rate(rating: Int) = launchOperation {
        client().rate(requireSelectedCall().id, rating)
    }

    fun report() = launchOperation {
        client().report(requireSelectedCall().id, "inappropriate_content")
    }

    fun blockHost() = launchOperation {
        val hostId = requireSelectedCall().hostId
        client().block(hostId, true)
        mutableUi.update {
            it.copy(destination = AppDestination.Home, selectedCall = null, followed = false)
        }
        refreshCallsInternal()
    }

    fun clearError() = mutableUi.update { it.copy(error = null) }

    private suspend fun connectToCall(
        call: Call,
        accessCode: String?,
        inviteToken: String?,
    ) {
        val api = client()
        val grant = api.join(call.id, accessCode, inviteToken)
        connectToCall(api, call, grant)
    }

    private suspend fun connectToCall(
        api: GuphupApiClient,
        call: Call,
        grant: JoinResponse,
    ) {
        audioRoom.connect(grant)
        val roomState = audioRoom.state.value
        if (roomState.connection != AudioRoomConnectionState.CONNECTED) {
            throw IllegalStateException(roomState.error ?: "Could not connect to the audio room.")
        }
        var confirmed = false
        var lastError: Throwable? = null
        for (attempt in 0 until 3) {
            try {
                api.confirmPresence(call.id)
                confirmed = true
                break
            } catch (error: Throwable) {
                lastError = error
                if (attempt < 2) delay(250)
            }
        }
        if (!confirmed) {
            audioRoom.disconnect()
            throw lastError ?: IllegalStateException("LiveKit presence was not confirmed.")
        }
        mutableUi.update {
            it.copy(
                destination = AppDestination.LiveRoom,
                activeCall = call,
                selectedCall = call,
            )
        }
    }

    private suspend fun refreshCallsInternal(keepDestination: Boolean = false) {
        mutableUi.update { it.copy(loading = true) }
        val calls = client().calls()
        mutableUi.update {
            it.copy(
                calls = calls,
                loading = false,
                destination = if (keepDestination) it.destination else AppDestination.Home,
            )
        }
    }

    private fun client(): GuphupApiClient {
        val state = mutableUi.value
        return GuphupApiClient(baseUrl = state.baseUrl, userId = state.profile.id)
    }

    private fun requireSelectedCall(): Call =
        requireNotNull(mutableUi.value.selectedCall) { "No call is selected." }

    private fun launchOperation(block: suspend () -> Unit) {
        viewModelScope.launch {
            mutableUi.update { it.copy(loading = true, error = null) }
            try {
                block()
            } catch (error: Throwable) {
                mutableUi.update {
                    it.copy(error = error.message ?: "The request could not be completed.")
                }
            } finally {
                mutableUi.update { it.copy(loading = false) }
            }
        }
    }

    override fun onCleared() {
        audioRoom.release()
        super.onCleared()
    }

    class Factory(
        private val application: Application,
    ) : ViewModelProvider.Factory {
        @Suppress("UNCHECKED_CAST")
        override fun <T : ViewModel> create(modelClass: Class<T>): T {
            require(modelClass.isAssignableFrom(GuphupViewModel::class.java))
            return GuphupViewModel(application) as T
        }
    }
}
