package com.guphub.app.data

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable enum class CallVisibility { @SerialName("public") PUBLIC, @SerialName("private") PRIVATE }
@Serializable enum class CallState { @SerialName("scheduled") SCHEDULED, @SerialName("live") LIVE, @SerialName("ending") ENDING, @SerialName("ended") ENDED }
@Serializable enum class ParticipantRole { @SerialName("host") HOST, @SerialName("cohost") COHOST, @SerialName("speaker") SPEAKER, @SerialName("listener") LISTENER }

@Serializable
data class QualityScore(
    val version: String,
    val total: Double,
    @SerialName("bayesian_rating") val bayesianRating: Double,
    val retention: Double,
    @SerialName("repeat_listeners") val repeatListeners: Double,
    @SerialName("follows_earned") val followsEarned: Double,
    @SerialName("schedule_reliability") val scheduleReliability: Double,
    val verified: Double,
    @SerialName("moderation_penalty") val moderationPenalty: Double,
    @SerialName("fraud_penalty") val fraudPenalty: Double,
)

@Serializable
data class Call(
    val id: String,
    @SerialName("host_id") val hostId: String,
    val title: String,
    val description: String? = null,
    val visibility: CallVisibility,
    val state: CallState,
    @SerialName("scheduled_at") val scheduledAt: String? = null,
    @SerialName("started_at") val startedAt: String? = null,
    @SerialName("ended_at") val endedAt: String? = null,
    @SerialName("participant_count") val participantCount: Long,
    val ranking: QualityScore,
)

@Serializable data class CreateCallRequest(val title: String, val description: String? = null, val visibility: CallVisibility, @SerialName("access_code") val accessCode: String? = null, @SerialName("scheduled_at") val scheduledAt: String? = null)
@Serializable data class CreateInviteRequest(val role: ParticipantRole)
@Serializable data class InviteResponse(@SerialName("invite_token") val inviteToken: String, @SerialName("expires_at") val expiresAt: String)
@Serializable data class JoinCallRequest(@SerialName("access_code") val accessCode: String? = null, @SerialName("invite_token") val inviteToken: String? = null)
@Serializable data class JoinResponse(@SerialName("livekit_url") val livekitUrl: String, val token: String, @SerialName("room_name") val roomName: String, @SerialName("participant_role") val participantRole: ParticipantRole, @SerialName("expires_at") val expiresAt: String)
data class JoinedCall(val grant: JoinResponse, val call: Call)
@Serializable data class ParticipationStatus(@SerialName("session_id") val sessionId: String, val active: Boolean, @SerialName("joined_at") val joinedAt: String, @SerialName("left_at") val leftAt: String? = null, @SerialName("reconnect_count") val reconnectCount: Int, @SerialName("verification_method") val verificationMethod: String? = null, @SerialName("verified_at") val verifiedAt: String? = null)
@Serializable data class RatingRequest(val rating: Int)
@Serializable data class ReportRequest(val reason: String, val details: String? = null)

@Serializable data class ErrorDetail(val code: String, val message: String)
@Serializable data class ErrorBody(val error: ErrorDetail)

data class DevProfile(val id: String, val name: String) {
    companion object {
        val profiles = listOf(
            DevProfile("11111111-1111-4111-8111-111111111111", "Host Alice"),
            DevProfile("22222222-2222-4222-8222-222222222222", "Listener Bob"),
        )
        val default = profiles.first()
    }
}
